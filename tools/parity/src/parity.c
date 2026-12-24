/* The reference build of Quake: runs QuakeSpasm's server, client, QuakeC and renderer code without a window, one frame after
   the other, and writes down what happened. The output is defined in docs/parity.md. Functions named __wrap_X stand in for X
   in all other files (ld --wrap), so QuakeSpasm itself needs almost no change. */
#include "parity.h"

double		parity_dt = 1.0 / 72.0;
unsigned int	parity_seed = 1;
static int	frame;			/* host frame, from 0 */
static FILE	*trace, *clc, *detail, *calls;
static const char *detail_frames = "";
static qboolean	want_client = true, want_server = true;

/* ---- numbers ---- */
u64 fnv (u64 h, const void *data, int n)
{
	const byte *p = (const byte *)data;
	while (n-- > 0) { h ^= *p++; h *= 0x100000001b3ull; }
	return h;
}
u64 fnv_i (u64 h, int v) { return fnv (h, &v, 4); }
u64 fnv_s (u64 h, const char *s) { return fnv (h, s, strlen (s) + 1); }
unsigned bits (float f) { unsigned u; memcpy (&u, &f, 4); return u; }
u64 bits64 (double d) { u64 u; memcpy (&u, &d, 8); return u; }

int __wrap_rand (void)
{
	parity_seed = parity_seed * 1103515245u + 12345u;
	return (parity_seed >> 16) & 0x7fff;
}

static unsigned int still_seed;
void Parity_StillSeed (double t) { still_seed = (unsigned int)(int)t; }
int Parity_StillRand (void)
{
	still_seed = still_seed * 1103515245u + 12345u;
	return (still_seed >> 16) & 0x7fff;
}
int Parity_ParticleRand (void)
{
	static unsigned int seed = 77;
	seed = seed * 1103515245u + 12345u;
	return (seed >> 16) & 0x7fff;
}

static qboolean detailed (void)
{
	const char *s = detail_frames;
	while (*s)
	{
		int a = strtol (s, (char **)&s, 10), b = a;
		if (*s == '-') b = strtol (s + 1, (char **)&s, 10);
		if (frame >= a && frame <= b) return true;
		if (*s != ',') return false;
		s++;
	}
	return false;
}

/* ---- types of the cells of entities and globals ---- */
enum { K_RAW, K_STRING, K_ENTITY, K_SKIP };
static byte	*field_kind, *global_kind;
static void	*kinds_for;

static ddef_t *FieldDefs (void) { return (ddef_t *)((byte *)progs + progs->ofs_fielddefs); }
static ddef_t *GlobalDefs (void) { return (ddef_t *)((byte *)progs + progs->ofs_globaldefs); }
static dfunction_t *Funcs (void) { return pr_functions; }

static int kind_of (int type)
{
	type &= ~DEF_SAVEGLOBAL;
	return type == ev_string ? K_STRING : type == ev_entity ? K_ENTITY : K_RAW;
}

static void find_kinds (void)
{
	int i, j, n, k;
	free (field_kind); free (global_kind);
	field_kind = calloc (progs->entityfields + 4, 1);
	global_kind = malloc (progs->numglobals + 4);
	memset (global_kind, 255, progs->numglobals + 4);
	for (i = 0; i < progs->numfielddefs; i++)
		if (FieldDefs ()[i].ofs < progs->entityfields && kind_of (FieldDefs ()[i].type) != K_RAW)
			field_kind[FieldDefs ()[i].ofs] = kind_of (FieldDefs ()[i].type);
	for (i = 1; i < progs->numglobaldefs; i++)
	{
		ddef_t *d = &GlobalDefs ()[i];
		n = (d->type & ~DEF_SAVEGLOBAL) == ev_vector ? 3 : 1;
		k = kind_of (d->type);
		if ((d->type & ~DEF_SAVEGLOBAL) == ev_void || (d->type & ~DEF_SAVEGLOBAL) >= ev_pointer || !*Parity_String (d->s_name)) continue;
		for (j = d->ofs; j < d->ofs + n && j < progs->numglobals; j++)
			global_kind[j] = global_kind[j] == 255 || global_kind[j] == k ? k : K_SKIP;
	}
	for (i = 0; i < progs->numglobals; i++)
		if (i < RESERVED_OFS || global_kind[i] == 255) global_kind[i] = K_SKIP;
	kinds_for = progs;
}

static int entity_number (int v) { return v % pr_edict_size ? v : v / pr_edict_size; }

static u64 hash_cell (u64 h, int kind, int v)
{
	switch (kind)
	{
	case K_STRING:	return fnv_s (h, Parity_String (v));
	case K_ENTITY:	return fnv_i (h, entity_number (v));
	case K_SKIP:	return h;
	default:	return fnv_i (h, v);
	}
}

/* ---- detail: every value that is not zero, by name ---- */
static void print_text (const char *s)
{
	fputc ('"', detail);
	for (; *s; s++)
		if (*s == '\n') fputs ("\\n", detail);
		else if (*s == '"' || *s == '\\') fprintf (detail, "\\%c", *s);
		else if ((byte)*s < 32 || (byte)*s > 126) fprintf (detail, "\\x%02x", (byte)*s);
		else fputc (*s, detail);
	fputc ('"', detail);
}

static void print_def (const char *owner, ddef_t *d, int *base)
{
	int type = d->type & ~DEF_SAVEGLOBAL, *v = base + d->ofs, i;
	const char *name = Parity_String (d->s_name);
	int len = strlen (name);

	if (!len || type == ev_void || type >= NUM_TYPE_SIZES) return;
	if (type == ev_float && len > 2 && name[len - 2] == '_' && strchr ("xyz", name[len - 1])) return;	/* part of a vector */
	for (i = 0; i < type_size[type] && !v[i]; i++) ;
	if (i == type_size[type]) return;
	if (type == ev_string && !*Parity_String (*v)) return;
	fprintf (detail, "%s.%s = ", owner, name);
	switch (type)
	{
	case ev_string:	print_text (Parity_String (*v)); break;
	case ev_entity:	fprintf (detail, "entity %d", entity_number (*v)); break;
	case ev_function: fprintf (detail, "function %s", *v > 0 && *v < progs->numfunctions ? Parity_String (Funcs ()[*v].s_name) : "?"); break;
	case ev_float:	fprintf (detail, "%08x", *v); break;
	case ev_vector:	fprintf (detail, "%08x %08x %08x", v[0], v[1], v[2]); break;
	default:	fprintf (detail, "int %d", *v); break;
	}
	fputc ('\n', detail);
}

static void detail_server (void)
{
	int i, j;
	char owner[16];
	fprintf (detail, "== server %d time %016llx edicts %d\n", frame, bits64 (sv.time), sv.num_edicts);
	for (i = 1; i < progs->numglobaldefs; i++)
	{
		ddef_t *d = &GlobalDefs ()[i];
		if (d->ofs >= RESERVED_OFS && d->ofs < progs->numglobals && global_kind[d->ofs] != K_SKIP)
		{	/* with the cell, because functions have locals of the same name */
			sprintf (owner, "g%d", d->ofs);
			print_def (owner, d, (int *)pr_globals);
		}
	}
	for (i = 0; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		if (e->free) continue;
		sprintf (owner, "e%d", i);
		for (j = 1; j < progs->numfielddefs; j++)
			print_def (owner, &FieldDefs ()[j], (int *)&e->v);
	}
}

/* ---- the server's side ---- */
typedef struct { int n; u64 h; } sum_t;
static sum_t	datagram, reliable;
static unsigned	seed_in;
static double	state_time;
static int	state_edicts;
static u64	state_globals, state_cells;
static qboolean	server_ran, server_started;
static byte	last_dgram[MAX_DATAGRAM], last_rel[MAX_MSGLEN * 2];
static int	last_dgram_n, last_rel_n;

static void add (sum_t *s, const sizebuf_t *m, byte *keep, int *keep_n, int keep_max)
{
	if (!s->n) s->h = FNV_START;
	s->h = fnv (s->h, m->data, m->cursize);
	if (*keep_n + m->cursize <= keep_max) { memcpy (keep + *keep_n, m->data, m->cursize); *keep_n += m->cursize; }
	s->n += m->cursize;
}

static void print_hex (FILE *f, const byte *p, int n) { while (n-- > 0) fprintf (f, "%02x", *p++); }

static void client_message (char kind, const sizebuf_t *m)
{
	if (!clc) return;
	/* what the client sends after the server has run is read in the next frame */
	fprintf (clc, "%c %d ", kind, server_ran ? frame + 1 : frame);
	print_hex (clc, m->data, m->cursize);
	fputc ('\n', clc);
}

int __real_NET_SendUnreliableMessage (struct qsocket_s *sock, sizebuf_t *m);
int __wrap_NET_SendUnreliableMessage (struct qsocket_s *sock, sizebuf_t *m)
{
	if (sv.active && sock == svs.clients[0].netconnection) add (&datagram, m, last_dgram, &last_dgram_n, sizeof (last_dgram));
	else if (sock == cls.netcon) client_message ('U', m);
	return __real_NET_SendUnreliableMessage (sock, m);
}
int __real_NET_SendMessage (struct qsocket_s *sock, sizebuf_t *m);
int __wrap_NET_SendMessage (struct qsocket_s *sock, sizebuf_t *m)
{
	if (svs.clients && sock == svs.clients[0].netconnection) add (&reliable, m, last_rel, &last_rel_n, sizeof (last_rel));
	else if (sock == cls.netcon) client_message ('R', m);
	return __real_NET_SendMessage (sock, m);
}

void __real_SV_SpawnServer (const char *name);
void __wrap_SV_SpawnServer (const char *name)
{
	unsigned before = parity_seed;
	__real_SV_SpawnServer (name);
	if (trace && want_server)
		fprintf (trace, "M %d %s %d %08x %08x\n", frame, name, sv.active ? sv.num_edicts : 0, before, parity_seed);
}

void __real_SV_ClearDatagram (void);
void __wrap_SV_ClearDatagram (void)		/* the first thing Host_ServerFrame calls */
{
	seed_in = parity_seed;
	server_started = true;
	__real_SV_ClearDatagram ();
}

void __real_SV_SendClientMessages (void);
void __wrap_SV_SendClientMessages (void)
{
	int i, j;
	if (kinds_for != progs) find_kinds ();
	state_time = sv.time;
	state_edicts = sv.num_edicts;
	state_globals = state_cells = FNV_START;
	for (i = RESERVED_OFS; i < progs->numglobals; i++)
		state_globals = hash_cell (state_globals, global_kind[i], ((int *)pr_globals)[i]);
	for (i = 0; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		if (e->free) continue;
		state_cells = fnv_i (state_cells, i);
		for (j = 0; j < progs->entityfields; j++)
			state_cells = hash_cell (state_cells, field_kind[j], ((int *)&e->v)[j]);
	}
	if (detail && detailed ()) detail_server ();
	__real_SV_SendClientMessages ();
	server_ran = true;
	if (!datagram.n) datagram.h = FNV_START;
	if (!reliable.n) reliable.h = FNV_START;
	if (trace && want_server)
		fprintf (trace, "S %d %016llx %d %016llx %016llx %d:%016llx %d:%016llx %08x %08x\n", frame, bits64 (state_time),
			state_edicts, state_globals, state_cells, datagram.n, datagram.h, reliable.n, reliable.h, seed_in, parity_seed);
	if (detail && detailed ())
	{
		fputs ("datagram ", detail); print_hex (detail, last_dgram, last_dgram_n);
		fputs ("\nreliable ", detail); print_hex (detail, last_rel, last_rel_n);
		fputs ("\n", detail);
	}
	datagram.n = reliable.n = last_dgram_n = last_rel_n = 0;
}

/* ---- what the server does inside a frame ---- */
static void put_vec (FILE *f, const float *v) { fprintf (f, " %08x %08x %08x", bits (v[0]), bits (v[1]), bits (v[2])); }

void __real_PR_ExecuteProgram (func_t fnum);
void __wrap_PR_ExecuteProgram (func_t fnum)
{
	if (calls && detailed ())
		fprintf (calls, "X %d %s %d %d %08x %08x\n", frame, fnum > 0 && fnum < progs->numfunctions ? Parity_String (Funcs ()[fnum].s_name) : "?",
			entity_number (pr_global_struct->self), entity_number (pr_global_struct->other), bits (pr_global_struct->time), parity_seed);
	__real_PR_ExecuteProgram (fnum);
}

trace_t __real_SV_Move (vec3_t start, vec3_t mins, vec3_t maxs, vec3_t end, int type, edict_t *pass);
trace_t __wrap_SV_Move (vec3_t start, vec3_t mins, vec3_t maxs, vec3_t end, int type, edict_t *pass)
{
	trace_t t = __real_SV_Move (start, mins, maxs, end, type, pass);
	if (!calls || !detailed ()) return t;
	fprintf (calls, "V %d", frame);
	put_vec (calls, start); put_vec (calls, mins); put_vec (calls, maxs); put_vec (calls, end);
	fprintf (calls, " %d %d %08x", type, pass ? NUM_FOR_EDICT (pass) : -1, bits (t.fraction));
	put_vec (calls, t.endpos); put_vec (calls, t.plane.normal);
	fprintf (calls, " %d %d\n", t.allsolid | t.startsolid << 1 | t.inopen << 2 | t.inwater << 3, t.ent ? NUM_FOR_EDICT (t.ent) : -1);
	return t;
}

edict_t *__real_SV_TestEntityPosition (edict_t *e);
edict_t *__wrap_SV_TestEntityPosition (edict_t *e)
{
	edict_t *hit = __real_SV_TestEntityPosition (e);
	if (calls && detailed ()) fprintf (calls, "P %d %d %d\n", frame, NUM_FOR_EDICT (e), hit ? 1 : 0);
	return hit;
}

/* ---- the client's side ---- */
static int	vis_n;
static u64	vis_h;
extern vec3_t	lightcolor;
extern float	v_blend[4];

void Parity_Sound (const char *kind, const char *name, int ent, int chan, const float *org, float vol, float atten)
{
	if (trace && want_client)
		fprintf (trace, "N %d %s %s %d %d %08x %08x %08x %08x %08x\n", frame, kind, name, ent, chan, bits (vol), bits (atten),
			bits (org[0]), bits (org[1]), bits (org[2]));
}

static u64 hash_entity (u64 h, entity_t *e)
{
	h = fnv_s (h, e->model ? e->model->name : "");
	h = fnv_i (h, e->frame);
	h = fnv_i (h, e->skinnum);
	h = fnv_i (h, e->alpha);
	h = fnv (h, e->origin, 12);
	return fnv (h, e->angles, 12);
}

static void print_entity (const char *what, int n, entity_t *e)
{
	fprintf (detail, "%s%d = %s frame %d skin %d alpha %d origin %08x %08x %08x angles %08x %08x %08x\n", what, n,
		e->model ? e->model->name : "-", e->frame, e->skinnum, e->alpha, bits (e->origin[0]), bits (e->origin[1]),
		bits (e->origin[2]), bits (e->angles[0]), bits (e->angles[1]), bits (e->angles[2]));
}

/* After the messages of the frame were read and the entities moved, before the view is drawn. */
int __real_CL_ReadFromServer (void);
int __wrap_CL_ReadFromServer (void)
{
	int i;
	__real_CL_ReadFromServer ();
	vis_n = cl_numvisedicts;
	vis_h = FNV_START;
	for (i = 0; i < vis_n; i++) vis_h = hash_entity (vis_h, cl_visedicts[i]);
	if (cls.state == ca_connected && detail && detailed ())
	{
		fprintf (detail, "== client %d time %016llx visible %d\n", frame, bits64 (cl.time), vis_n);
		for (i = 0; i < vis_n; i++) print_entity ("v", i, cl_visedicts[i]);
	}
	return 0;
}

static qboolean light_on (dlight_t *l) { return l->die >= cl.time && l->radius; }

static u64 hash_particle (particle_t *p)
{
	u64 h = fnv (FNV_START, p->org, 12);
	h = fnv (h, &p->color, 4);
	h = fnv (h, p->vel, 12);
	/* the others keep whatever the last particle in this place left */
	if (p->type == pt_fire || p->type == pt_explode || p->type == pt_explode2) h = fnv (h, &p->ramp, 4);
	h = fnv (h, &p->die, 4);
	return fnv_i (h, p->type == pt_slowgrav ? pt_grav : p->type);	/* both move alike, the port has one */
}

/* Called once a frame, after the view was drawn and the particles have moved, before the lights fade. */
void S_Update (vec3_t origin, vec3_t forward, vec3_t right, vec3_t up)
{
	int i, np = 0, nl = 0;
	u64 ph = 0, lh = FNV_START, sh = FNV_START, bh, th;
	particle_t *p;
	float *o = r_refdef.vieworg, *a = r_refdef.viewangles;

	if (cls.state != ca_connected) return;
	for (p = Parity_Particles (); p; p = p->next, np++) ph += hash_particle (p);
	for (i = 0; i < MAX_DLIGHTS; i++)
	{
		dlight_t *l = &cl_dlights[i];
		if (!light_on (l)) continue;
		nl++;
		lh = fnv_i (lh, l->key);
		lh = fnv (lh, l->origin, 12);
		lh = fnv (lh, &l->radius, 4); lh = fnv (lh, &l->die, 4); lh = fnv (lh, &l->decay, 4); lh = fnv (lh, &l->minlight, 4);
		lh = fnv (lh, l->color, 12);
	}
	for (i = 0; i < MAX_LIGHTSTYLES; i++) sh = fnv_i (sh, d_lightstylevalue[i]);
	if (cls.signon == SIGNONS) V_CalcBlend ();	/* it may be from before the tints faded */
	bh = fnv (FNV_START, v_blend, 16);
	th = fnv (FNV_START, cl.stats, sizeof (cl.stats));
	th = fnv_i (fnv_i (fnv_i (fnv_i (th, cl.items), cl.intermission), cl.onground), cl.inwater);
	if (trace && want_client)
		fprintf (trace, "C %d %016llx %d %08x %08x %08x %08x %08x %08x %d:%016llx %d:%016llx %d:%016llx %016llx %016llx %016llx %s:%d:%d %08x\n",
			frame, bits64 (cl.time), cls.signon, bits (o[0]), bits (o[1]), bits (o[2]), bits (a[0]), bits (a[1]), bits (a[2]),
			vis_n, vis_h, np, ph, nl, lh, sh, bh, th, cl.viewent.model ? cl.viewent.model->name : "-", cl.viewent.frame,
			cl_numvisedicts - vis_n, parity_seed);
	if (detail && detailed ())
	{
		fprintf (detail, "== view %d time %016llx\n", frame, bits64 (cl.time));
		fprintf (detail, "vieworg = %08x %08x %08x\nviewangles = %08x %08x %08x\n", bits (o[0]), bits (o[1]), bits (o[2]),
			bits (a[0]), bits (a[1]), bits (a[2]));
		fprintf (detail, "blend = %08x %08x %08x %08x\n", bits (v_blend[0]), bits (v_blend[1]), bits (v_blend[2]), bits (v_blend[3]));
		print_entity ("gun", 0, &cl.viewent);
		for (i = vis_n; i < cl_numvisedicts; i++) print_entity ("static", i - vis_n, cl_visedicts[i]);
		for (i = 0; i < MAX_CL_STATS; i++) if (cl.stats[i]) fprintf (detail, "stat%d = %d\n", i, cl.stats[i]);
		fprintf (detail, "items = %d\nintermission = %d\nonground = %d\ninwater = %d\n", cl.items, cl.intermission, cl.onground, cl.inwater);
		for (i = 0; i < MAX_LIGHTSTYLES; i++) if (d_lightstylevalue[i] != 256) fprintf (detail, "style%d = %d\n", i, d_lightstylevalue[i]);
		for (i = 0; i < MAX_DLIGHTS; i++)
		{
			dlight_t *l = &cl_dlights[i];
			if (light_on (l))
				fprintf (detail, "dlight%d = key %d origin %08x %08x %08x radius %08x die %08x decay %08x minlight %08x colour %08x %08x %08x\n",
					i, l->key, bits (l->origin[0]), bits (l->origin[1]), bits (l->origin[2]), bits (l->radius), bits (l->die),
					bits (l->decay), bits (l->minlight), bits (l->color[0]), bits (l->color[1]), bits (l->color[2]));
		}
		for (p = Parity_Particles (); p; p = p->next)
			fprintf (detail, "particle = %08x %08x %08x colour %08x vel %08x %08x %08x ramp %08x die %08x type %d\n", bits (p->org[0]),
				bits (p->org[1]), bits (p->org[2]), bits (p->color), bits (p->vel[0]), bits (p->vel[1]), bits (p->vel[2]),
				bits (p->ramp), bits (p->die), p->type);
	}
}

/* ---- the program ---- */
static void Viewangles_f (void)
{
	int i;
	if (Cmd_Argc () != 4) { Con_Printf ("viewangles pitch yaw roll\n"); return; }
	for (i = 0; i < 3; i++) cl.viewangles[i] = Q_atof (Cmd_Argv (i + 1));
	V_StopPitchDrift ();		/* as looking with the mouse does */
}

void Parity_Commands (void)		/* from VID_Init: later is too late for a new command */
{
	Cmd_AddCommand ("viewangles", Viewangles_f);
	Oracle_Init ();
}

/* the script: "frame command", in the order of the frames */
static struct { int frame; char text[250]; } *script;
static int	script_n, script_at;

static void read_script (const char *path)
{
	char line[300];
	int f, used, n;
	FILE *in = fopen (path, "r");
	if (!in) Sys_Error ("cannot read %s", path);
	script = malloc (sizeof (*script) * 20000);
	while (fgets (line, sizeof (line), in) && script_n < 20000)
	{
		used = 0;
		if (sscanf (line, "%d %n", &f, &used) != 1 || !used) continue;	/* comments and empty lines */
		n = strlen (line);
		while (n && (line[n - 1] == '\n' || line[n - 1] == '\r')) line[--n] = 0;
		if (script_n && f < script[script_n - 1].frame) Sys_Error ("%s: frame %d comes too late", path, f);
		script[script_n].frame = f;
		q_strlcpy (script[script_n++].text, line + used, sizeof (script[0].text));
	}
	fclose (in);
}

static const char *arg (const char *name, const char *otherwise)
{
	int i = COM_CheckParm (name);
	return i && i < com_argc - 1 ? com_argv[i + 1] : otherwise;
}

static FILE *out (const char *name)
{
	FILE *f;
	const char *path = arg (name, NULL);
	if (!path) return NULL;
	f = fopen (path, "w");
	if (!f) Sys_Error ("cannot write %s", path);
	return f;
}

void Parity_Close (void)
{
	if (cls.demorecording && cls.demofile) fflush (cls.demofile);
	if (trace) fclose (trace);
	if (clc) fclose (clc);
	if (detail) fclose (detail);
	if (calls) fclose (calls);
	trace = clc = detail = calls = NULL;
}

int main (int argc, char **argv)
{
	static quakeparms_t parms;
	static byte heap[512 << 20] __attribute__ ((aligned (64)));
	const char *s;
	int frames;

	host_parms = &parms;
	COM_InitArgv (argc, argv);
	parms.argc = argc;
	parms.argv = argv;
	parms.basedir = parms.userdir = arg ("-basedir", ".");
	parms.memsize = sizeof (heap);
	parms.membase = heap;
	Sys_Init ();
	Host_Init ();

	s = arg ("-dt", "1/72");
	parity_dt = strchr (s, '/') ? atof (s) / atof (strchr (s, '/') + 1) : atof (s);
	frames = atoi (arg ("-frames", "200"));
	trace = out ("-trace");
	clc = out ("-clc");
	detail = out ("-detailout");
	calls = out ("-calls");
	detail_frames = arg ("-detail", "");
	want_client = !COM_CheckParm ("-serveronly");
	if ((s = arg ("-script", NULL))) read_script (s);
	parity_seed = strtoul (arg ("-seed", "1"), NULL, 10);
	realtime = 0;
	key_dest = key_game;
	cls.demonum = -1;

	Cbuf_AddText (va ("sv_protocol %s\nskill %s\n", arg ("-protocol", "666"), arg ("-skill", "1")));
	if ((s = arg ("-cvars", NULL))) Cbuf_AddText (va ("%s\n", s));
	if ((s = arg ("-map", NULL))) Cbuf_AddText (va ("map %s\n", s));
	if ((s = arg ("-demo", NULL))) Cbuf_AddText (va ("playdemo %s\n", s));

	for (frame = 0; frame < frames; frame++)
	{
		for (; script_at < script_n && script[script_at].frame <= frame; script_at++)
			Cbuf_AddText (va ("%s\n", script[script_at].text));
		server_ran = false;
		Host_Frame (parity_dt);
		if (arg ("-demo", NULL) && !cls.demoplayback) break;
	}
	if (cls.demorecording) CL_Stop_f ();
	Parity_Close ();
	return 0;
}
