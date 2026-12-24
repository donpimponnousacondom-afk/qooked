/* Runs QuakeSpasm's own pr_exec.c and pr_edict.c without the engine: the numbers in pkg/progs/src/*_tests.blood come from here.
 *
 *   vmref PROGS grid              one line for each opcode: hashes of the globals over a grid of operands
 *   vmref PROGS diff ROUNDS       runs every function with made-up builtins, hashes what each one leaves (LINES=1: one line each)
 *   vmref PROGS fuzz ROUNDS       runs random programs of all opcodes, hashes what they leave (LINES=1: one line each)
 *   vmref PROGS trace OUT T F...  console text of functions F; T=1: every builtin switches tracing on
 *   vmref PROGS ents IN OUT OUT2  reads the entity text IN, writes a saved game and what ED_Print says
 *   vmref PROGS save OUT OUT2     the same for entities with a value of the right type in every field
 *   vmref PROGS bench F...        nanoseconds for each statement of functions F
 *   vmref PROGS mix ROUNDS LIST   the same for all functions with numbers in the file LIST */
#include "quakedef.h"

vec3_t vec3_origin;
server_t sv;
svs_t svs = {1};
cvar_t deathmatch;
int current_skill = 1, com_filesize, echo;
jmp_buf host_jmp;
char host_err[1024];
static char last_print[1024];
static const char *progname;

void Con_Printf (const char *f, ...)
{
	va_list a;
	char b[2048];
	va_start (a, f);
	vsnprintf (b, sizeof b, f, a);
	va_end (a);
	strncpy (last_print, b, sizeof last_print - 1);
	if (echo) fputs (b, stdout);
}

/* PR_RunError prints its message and then calls this with "Program error": keep the message. */
void Host_Error (const char *f, ...)
{
	va_list a;
	va_start (a, f);
	vsnprintf (host_err, sizeof host_err, f, a);
	va_end (a);
	if (!strcmp (host_err, "Program error"))
	{
		strcpy (host_err, last_print);
		char *n = strchr (host_err, '\n');
		if (n) *n = 0;
	}
	longjmp (host_jmp, 1);
}

size_t q_strlcpy (char *d, const char *s, size_t n)
{
	size_t l = strlen (s);
	if (n)
	{
		size_t m = l < n - 1 ? l : n - 1;
		memcpy (d, s, m);
		d[m] = 0;
	}
	return l;
}

void CRC_Init (unsigned short *c) { *c = 0xffff; }
void CRC_ProcessByte (unsigned short *c, byte b)
{
	unsigned x = *c ^ (b << 8);
	for (int i = 0; i < 8; i++) x = x & 0x8000 ? ((x << 1) ^ 0x1021) & 0xffff : (x << 1) & 0xffff;
	*c = x;
}

static byte *slurp (const char *name, int *len)
{
	FILE *f = fopen (name, "rb");
	if (!f) { perror (name); exit (2); }
	fseek (f, 0, SEEK_END);
	*len = ftell (f);
	rewind (f);
	/* Room behind the file: the globals are its last lump, and operands may point past them. */
	byte *b = calloc (1, *len + 400000);
	if (fread (b, 1, *len, f) != (size_t)*len) exit (2);
	fclose (f);
	return b;
}
byte *COM_LoadHunkFile (const char *n, void *x) { return slurp (progname, &com_filesize); }

/* The generator of pkg/q: q.Rand. */
static unsigned seed = 1;
static int rnd (void) { seed = seed * 1103515245 + 12345; return (seed >> 16) & 0x7fff; }

#define G ((int *)pr_globals)
static unsigned calls;
static int made_up, trace_on;

/* The same as fake_builtin in exec_tests.blood. For benchmarks only fabs works. */
static void builtin (int n)
{
	calls++;
	if (trace_on) pr_trace = 1;
	if (!made_up)
	{
		if (n == 43) pr_globals[1] = fabsf (pr_globals[4]);
		return;
	}
	int r = rnd ();
	G[2] = G[3] = 0;
	switch (n)
	{
	case 14: case 17: case 18: case 20: case 47: G[1] = r & 7; break;
	case 26: case 27: case 81: G[1] = 0; break;
	case 1: case 12: case 15: case 9:
		pr_globals[1] = (r & 63) - 32;
		pr_globals[2] = (r >> 6 & 63) - 32;
		pr_globals[3] = (r >> 9) - 32;
		break;
	default: pr_globals[1] = r % 5;
	}
}
#define B(n) static void b##n (void) { builtin (n); }
#define TEN(d) B(d##0) B(d##1) B(d##2) B(d##3) B(d##4) B(d##5) B(d##6) B(d##7) B(d##8) B(d##9)
B(0) B(1) B(2) B(3) B(4) B(5) B(6) B(7) B(8) B(9)
TEN(1) TEN(2) TEN(3) TEN(4) TEN(5) TEN(6) TEN(7) TEN(8) TEN(9)
#define ROW(d) b##d##0, b##d##1, b##d##2, b##d##3, b##d##4, b##d##5, b##d##6, b##d##7, b##d##8, b##d##9
static const builtin_t table[] = {b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, ROW(1), ROW(2), ROW(3), ROW(4), ROW(5), ROW(6), ROW(7), ROW(8), ROW(9)};
const builtin_t *pr_builtins = table;
const int pr_numbuiltins = 100;

static unsigned h;
static void hash (unsigned x) { for (int i = 0; i < 4; i++) { h ^= (x >> (8 * i)) & 255; h *= 16777619u; } }
static unsigned canon (unsigned x) { return (x & 0x7fffffff) > 0x7f800000 ? 0x7fc00000 : x; }

static void edicts (int max, int used)
{
	sv.max_edicts = max;
	sv.num_edicts = used;
	sv.edicts = calloc (max, pr_edict_size);
}
static double now (void) { struct timespec t; clock_gettime (CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }

static unsigned vals[] = {0, 0x80000000, 0x3f800000, 0xbf800000, 0x3dcccccd, 0x406ccccd, 0xc06ccccd, 0x501502f9, 0xd01502f9, 0x4f000000,
	0xcf000000, 0x4effffff, 0x4b800001, 0x7f800000, 0xff800000, 0x7fc00000, 0xffc00000, 0x7f800001, 1, 0x3f7fffff, 0x7f7fffff,
	0x437f0000, 0x45800400};
#define NV 23

static void grid (void)
{
	static int ops[] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 18, 19, 20, 21, 22, 23, 31, 32, 33, 34, 35, 36, 44, 45, 47, 48,
		62, 63, 64, 65, 43, OP_EQ_S, OP_NE_S, OP_NOT_S};
	static int lay[3][3] = {{100, 110, 120}, {100, 101, 100}, {100, 100, 101}};
	static int str[] = {0, 1, 5, 100, 101, 2000, 2001, 2002, 41000, 41611};
	dfunction_t *f = &pr_functions[1];
	f->first_statement = 1;
	f->locals = f->numparms = 0;
	for (unsigned o = 0; o < Q_COUNTOF (ops); o++)
	{
		int s = ops[o] == OP_EQ_S || ops[o] == OP_NE_S || ops[o] == OP_NOT_S, n = s ? 10 : NV;
		printf ("%d", ops[o]);
		for (int l = 0; l < 3; l++)
		{
			h = 2166136261u;
			for (int i = 0; i < n; i++) for (int j = 0; j < n; j++)
			{
				for (int k = 95; k < 130; k++) G[k] = 0x11110000 + k;
				for (int k = 0; k < 3; k++) G[lay[l][1] + k] = s ? str[(j + k) % n] : vals[(j + k * 5) % n];
				for (int k = 0; k < 3; k++) G[lay[l][0] + k] = s ? str[(i + k) % n] : vals[(i + k * 3) % n];
				pr_statements[1] = (dstatement_t){ops[o], lay[l][0], lay[l][1], lay[l][2]};
				pr_statements[2] = (dstatement_t){0, 0, 0, 0};
				PR_ExecuteProgram (1);
				for (int k = 95; k < 130; k++) hash (ops[o] == OP_NE_S && k == lay[l][2] ? (pr_globals[k] != 0) : canon (G[k]));
				if (ops[o] == OP_RETURN) for (int k = 1; k < 4; k++) hash (canon (G[k]));
			}
			printf (" %08x", h);
		}
		puts ("");
	}
}

/* The same as random_entities in exec_tests.blood. */
static void random_entities (void)
{
	if (!sv.edicts) edicts (64, 64);
	for (int e = 0; e < 64; e++) for (int i = 1; i < progs->numfielddefs; i++)
	{
		ddef_t *d = (ddef_t *)((byte *)progs + progs->ofs_fielddefs) + i;
		const char *name = PR_GetString (d->s_name);
		int l = strlen (name);
		if (l > 1 && name[l - 2] == '_') continue;
		int *v = (int *)&EDICT_NUM (e)->v + d->ofs, r = rnd ();
		switch (d->type)
		{
		case ev_string: v[0] = r & 1 ? 0 : r % 1000; break;
		case ev_float: ((float *)v)[0] = (r % 200) - 20; break;
		case ev_vector: for (int k = 0; k < 3; k++) ((float *)v)[k] = (rnd () % 400) - 200; break;
		case ev_entity: v[0] = r & 7; break;
		default: break;
		}
	}
}

static void set_stage (int f, int time)
{
	pr_global_struct->self = 1 + (f & 7);
	pr_global_struct->other = 1 + (f * 3 & 7);
	pr_global_struct->time = time;
}

static void diff (int rounds)
{
	static byte skip[70000];
	unsigned acc = 2166136261u;
	volatile int faults = 0;
	made_up = 1;
	skip[2] = skip[3] = 1;
	for (int i = 0; i < progs->numstatements; i++) if (pr_statements[i].op == OP_ADDRESS) skip[(unsigned short)pr_statements[i].c] = 1;
	random_entities ();
	for (volatile int r = 0; r < rounds; r++) for (volatile int f = 1; f < progs->numfunctions; f++)
	{
		volatile int bad = 0;
		if (pr_functions[f].first_statement <= 0) continue;
		set_stage (f, 10 + r);
		if (setjmp (host_jmp)) bad = 1;
		else PR_ExecuteProgram (f);
		if (bad)
		{
			faults++;
			h = acc;
			for (char *c = host_err; *c; c++) hash (*c);
			acc = h;
			PR_Reset ();
		}
		h = 2166136261u;
		for (int i = 0; i < progs->numglobals; i++) if (!skip[i]) hash (canon (G[i]));
		if ((f & 15) == 0 || bad)
			for (int e = 0; e < 64; e++) for (int i = 0; i < progs->entityfields; i++) hash (canon (((unsigned *)&EDICT_NUM (e)->v)[i]));
		unsigned state = h;
		h = acc;
		hash (state);
		acc = h;
		if (getenv ("LINES")) printf ("%d %d %08x %u %s\n", r, f, state, calls, bad ? host_err : "");
	}
	printf ("diff %08x calls %u faults %d\n", acc, calls, faults);
}

/* The same as random_program in fuzz_tests.blood. */
/* A jump from statement I that stays in the program. */
static int target (int i, int r)
{
	int d = r % 12 ? 1 + r % 7 : -(r % 5);
	return i + d < 1 ? 1 - i : i + d > 60 ? 60 - i : d;
}
#define ADDR(e, f) ((int)((byte *)((int *)&EDICT_NUM (e)->v + (f)) - (byte *)sv.edicts))
static void random_program (void)
{
	for (int i = 1; i < 60; i++)
	{
		int op = rnd () % 66, a = 100 + rnd () % 17, b = 100 + rnd () % 17, c = 100 + rnd () % 17, r = rnd ();
		if (op == OP_IF || op == OP_IFNOT) b = target (i, r);
		else if (op == OP_GOTO) a = target (i, r);
		else if (op >= OP_CALL0 && op <= OP_CALL8) a = 130 + r % 6;
		else if (op >= OP_LOAD_F && op <= OP_ADDRESS)
		{
			a = 120 + r % 4;
			b = 124 + (r >> 4) % 4;
			if (op == OP_ADDRESS) c = 140 + (r >> 8) % 4;
		}
		else if (op >= OP_STOREP_F && op <= OP_STOREP_FNC) b = 140 + r % 4;
		else if (op == OP_EQ_S || op == OP_NE_S || op == OP_NOT_S) { a = 150 + r % 4; b = 150 + (r >> 4) % 4; }
		/* Most programs go on: few statements end one. */
		else if ((op == OP_DONE || op == OP_RETURN) && r % 2) op = OP_ADD_F;
		if (r % 5 == 0 && i > 1 && pr_statements[i - 1].op != OP_GOTO)
		{	/* A test of what the statement before has stored. */
			op = OP_IFNOT;
			a = (unsigned short)pr_statements[i - 1].c;
			b = target (i, r >> 5);
			if (a < 100 || a > 116) a = 100;
		}
		pr_statements[i] = (dstatement_t){op, a, b, c};
	}
	pr_statements[60] = (dstatement_t){OP_RETURN, 100, 0, 0};
	for (int i = 1; i < 6; i++)
	{
		dfunction_t *f = &pr_functions[i];
		f->first_statement = i == 1 ? 1 : 1 + rnd () % 59;
		f->parm_start = 100 + rnd () % 6;
		f->locals = rnd () % 12 + (i == 5 ? 40 : 0);
		f->numparms = rnd () % 5;
		for (int k = 0; k < 8; k++) f->parm_size[k] = 1 + rnd () % 3;
		f->profile = 0;
	}
	pr_functions[6].first_statement = -5;
	for (int i = 95; i < 160; i++) G[i] = vals[rnd () % NV];
	for (int i = 0; i < 4; i++)
	{
		int r = rnd ();
		G[120 + i] = r % 8;
		G[124 + i] = (r >> 4) % 190;
		G[140 + i] = ADDR (1 + r % 7, (r >> 5) % 190);
		G[150 + i] = r % 3 ? 2000 + r % 3 : 0;
	}
	for (int i = 0; i < 6; i++) { int r = rnd (); G[130 + i] = r % 3 ? 6 : r % 5; }
	pr_global_struct->self = 1 + rnd () % 7;
	pr_global_struct->time = 10;
}

static void fuzz (int rounds)
{
	unsigned acc = 2166136261u;
	made_up = 1;
	edicts (8, 8);
	/* PR_RunError prints globals, and reads wild pointers where a function or field number is random. */
	for (int i = 0; i < progs->numglobaldefs; i++) ((ddef_t *)((byte *)progs + progs->ofs_globaldefs))[i].type = ev_float;
	for (volatile int r = 0; r < rounds; r++)
	{
		volatile int bad = 0;
		pr_argc = 0;
		random_program ();
		if (setjmp (host_jmp)) bad = 1;
		else PR_ExecuteProgram (1);
		h = 2166136261u;
		if (bad)
		{
			for (char *c = host_err; *c; c++) hash (*c);
			hash (pr_xstatement);
			hash (pr_xfunction - pr_functions);
			hash (pr_argc);
			PR_Reset ();
		}
		for (int i = 1; i < 4; i++) hash (canon (G[i]));
		for (int i = 95; i < 160; i++) if (i < 140 || i > 143) hash (canon (G[i]));
		for (int i = 1; i < 7; i++) hash (pr_functions[i].profile);
		for (int e = 0; e < 8; e++) for (int i = 0; i < progs->entityfields; i++) hash (canon (((unsigned *)&EDICT_NUM (e)->v)[i]));
		unsigned state = h;
		h = acc;
		hash (state);
		acc = h;
		if (getenv ("LINES")) printf ("%d %08x %u %s\n", r, state, calls, bad ? host_err : "");
	}
	printf ("fuzz %08x calls %u\n", acc, calls);
}

static void write_all (const char *saved, const char *printed)
{
	FILE *f = fopen (saved, "wb");
	for (int i = 0; i < sv.num_edicts; i++) ED_Write (f, EDICT_NUM (i));
	ED_WriteGlobals (f);
	fclose (f);
	if (!freopen (printed, "wb", stdout)) exit (2);
	echo = 1;
	for (int i = 0; i < sv.num_edicts; i++) ED_Print (EDICT_NUM (i));
	fflush (stdout);
}

static void save (const char *saved, const char *printed)
{
	random_entities ();
	for (int i = 0; i < NV; i++)
	{
		edict_t *e = EDICT_NUM (i);
		*(int *)&e->v.health = vals[i];
		for (int k = 0; k < 3; k++) ((int *)e->v.origin)[k] = vals[(i + k) % NV];
		e->alpha = i * 11;
		e->v.think = i;
	}
	write_all (saved, printed);
}

/* ED_LoadFromFile without programs; every seventh entity is freed, one second later each time. */
static void ents (const char *in, const char *saved, const char *printed)
{
	int n, k = 0;
	const char *s = (const char *)slurp (in, &n);
	edicts (600, 2);
	while ((s = COM_Parse (s)))
	{
		edict_t *e = k ? ED_Alloc () : sv.edicts;
		k++;
		s = ED_ParseEdict (s, e);
		if (k % 7 == 0) { sv.time = k / 7; ED_Free (e); }
	}
	write_all (saved, printed);
}

static long statements (int clear)
{
	long n = 0;
	for (int k = 0; k < progs->numfunctions; k++) { n += pr_functions[k].profile; if (clear) pr_functions[k].profile = 0; }
	return n;
}

static void bench (const char *name)
{
	int f = 0;
	double best = 1e9;
	long n = 0;
	for (int i = progs->numfunctions - 1; i > 0; i--) if (!strcmp (PR_GetString (pr_functions[i].s_name), name)) f = i;
	edicts (64, 64);
	sv.state = ss_loading;
	pr_global_struct->self = EDICT_TO_PROG (EDICT_NUM (1));
	for (int i = 0; i < 60; i++)
	{
		statements (1);
		double t = now ();
		PR_ExecuteProgram (f);
		t = now () - t;
		if (t < best) best = t;
		n = statements (0);
	}
	printf ("%-12s %ld statements %8.3f ms %6.3f ns/statement result %g\n", name, n, best * 1e3, best * 1e9 / n, pr_globals[1]);
}

static void mix (int rounds, const char *list)
{
	static int fs[20000];
	volatile int n = 0, faults = 0;
	double best = 1e9;
	long all = 0;
	FILE *f = fopen (list, "r");
	if (!f) { perror (list); exit (2); }
	while (n < 20000 && fscanf (f, "%d", &fs[n]) == 1) n++;
	fclose (f);
	made_up = 1;
	random_entities ();
	for (volatile int r = 0; r < rounds; r++)
	{
		statements (1);
		volatile double t = now ();
		for (volatile int i = 0; i < n; i++)
		{
			set_stage (fs[i], 10);
			if (setjmp (host_jmp)) { faults++; PR_Reset (); }
			else PR_ExecuteProgram (fs[i]);
		}
		double per = now () - t;
		long k = statements (0);
		all += k;
		per /= k;
		if (per < best) best = per;
	}
	printf ("mix %ld statements %u calls %d faults, best round %.3f ns/statement\n", all, calls, faults, best * 1e9);
}

int main (int c, char **v)
{
	if (c < 3) { fputs ("see the top of main.c\n", stderr); return 2; }
	progname = v[1];
	if (setjmp (host_jmp)) { printf ("error: %s\n", host_err); return 1; }
	PR_LoadProgs ();
	sv.state = ss_active;
	sv.active = 1;
	const char *m = v[2];
	if (!strcmp (m, "grid")) grid ();
	else if (!strcmp (m, "diff") && c > 3) diff (atoi (v[3]));
	else if (!strcmp (m, "fuzz") && c > 3) fuzz (atoi (v[3]));
	else if (!strcmp (m, "ents") && c > 5) ents (v[3], v[4], v[5]);
	else if (!strcmp (m, "save") && c > 4) save (v[3], v[4]);
	else if (!strcmp (m, "mix") && c > 4) mix (atoi (v[3]), v[4]);
	else if (!strcmp (m, "bench")) for (int i = 3; i < c; i++) bench (v[i]);
	else if (!strcmp (m, "trace") && c > 5)
	{
		made_up = 1;
		random_entities ();
		if (!freopen (v[3], "wb", stdout)) return 2;
		echo = 1;
		trace_on = atoi (v[4]);
		for (volatile int i = 5; i < c; i++)
		{
			set_stage (atoi (v[i]), 10);
			if (setjmp (host_jmp)) PR_Reset ();
			else PR_ExecuteProgram (atoi (v[i]));
		}
		fflush (stdout);
	}
	else return 2;
	return 0;
}
