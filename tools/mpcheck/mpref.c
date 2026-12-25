/* One player or server of a network game, made of QuakeSpasm's own code without window, sound and GPU. It takes the same options and
   script as app/src/mp.blood and writes the same report; the format is described there. tools/mpcheck.sh builds and runs it. */
#include "quakedef.h"
#include <time.h>
#include <unistd.h>
#include <signal.h>

static double	speed = 1, begun;
static FILE	*file, *report;			/* the report, and the lines of this turn of the program, which wait in `turn` */
static char	*turn;
static size_t	turn_size;
static float	before = -1;			/* when this turn began: the last time that a line was written for ... */
static double	computed;			/* ... and for how long the program had computed */
static qboolean	aiming, serving, paused;
static float	last_s = -1, last_c = -1;
static double	heard;				/* when the last message came */
static char	map_now[64];
static char	told[MAX_SCOREBOARD][80];
static char	noted[MAX_SCOREBOARD];		/* what the server has written for the time last_s: nothing, W or S */
static char	said[1 << 17];			/* the console since the last line of the report */

/* ---- what null_sys.c leaves to the program ---- */
double Sys_DoubleTime (void)
{
	struct timespec t;
	clock_gettime (CLOCK_MONOTONIC, &t);
	return (t.tv_sec + t.tv_nsec * 1e-9) * speed - begun;
}
void Sys_Sleep (unsigned long ms) { usleep (ms * 1000 / speed); }
void Parity_Commands (void) {}
void S_Update (vec3_t origin, vec3_t forward, vec3_t right, vec3_t up) {}

static unsigned bits (float f) { unsigned u; memcpy (&u, &f, 4); return u; }
static void vec (const float *v) { fprintf (report, " %08x %08x %08x", bits (v[0]), bits (v[1]), bits (v[2])); }

/* The turn of the program that is over took so many seconds. If that was long, the report says so before it says what happened in the turn:
   some of that came only after the program had stood still. */
static void end_turn (double seconds)
{
	struct timespec t;
	double was = computed;
	if (!report) return;
	clock_gettime (CLOCK_PROCESS_CPUTIME_ID, &t);
	computed = (t.tv_sec + t.tv_nsec * 1e-9) * speed;
	if (seconds > 0.25) fprintf (file, "H %08x %d %d\n", bits (before), (int)(seconds * 1000), (int)((computed - was) * 1000));
	fflush (report);
	fwrite (turn, 1, turn_size, file);
	rewind (report);
	before = serving ? last_s : last_c;
}
/* Whatever ends this program comes by here. */
void Parity_Close (void)
{
	if (!report) return;
	if (serving) fprintf (report, "Q %08x 0\n", bits (last_s));
	end_turn (0);
	fclose (report);
	fclose (file);
	report = NULL;
}

static void new_map (float t, int protocol, int maxclients, const char *name);
void Parity_Sound (const char *kind, const char *name, int ent, int chan, const float *org, float vol, float atten)
{
	if (!report || cls.signon != SIGNONS || strcmp (kind, "start")) return;
	if (!map_now[0]) new_map (cl.mtime[0], cl.protocol, cl.maxclients, cl.mapname);
	fprintf (report, "N %08x %d %d", bits (cl.mtime[0]), ent, chan);
	vec (org);
	fprintf (report, " %s\n", name);
}

/* ---- the report ---- */
static void tell_player (float t, int slot, int frags, int colors, const char *name)
{
	char line[80], *s;
	if (*name) q_snprintf (line, sizeof (line), "%d %d %s", frags, colors, name); else strcpy (line, "-");
	for (s = line; *s; s++) if (*s == '\n') *s = ' ';
	if (!strcmp (line, told[slot])) return;
	strcpy (told[slot], line);
	fprintf (report, "P %08x %d %s\n", bits (t), slot, line);
}
static void new_map (float t, int protocol, int maxclients, const char *name)
{
	int i;
	q_strlcpy (map_now, name, sizeof (map_now));
	last_c = -1;	/* the clock starts anew in each map: the first message can have the time of the last one of the map before */
	for (i = 0; i < MAX_SCOREBOARD; i++) strcpy (told[i], "-");
	fprintf (report, "M %08x %d %d %s\n", bits (t), protocol, maxclients, name);
}

/* What the console says is kept until the physics has run: the report wants the time after it. */
void __real_Sys_Printf (const char *fmt, ...);
void __wrap_Sys_Printf (const char *fmt, ...)
{
	char text[8192];
	va_list ap;
	va_start (ap, fmt);
	q_vsnprintf (text, sizeof (text), fmt, ap);
	va_end (ap);
	__real_Sys_Printf ("%s", text);
	if (serving) q_strlcat (said, text, sizeof (said));
}
static void note_console (float t)
{
	char *line, *end;
	for (line = said; *line; line = end)
	{
		fprintf (report, "T %08x ", bits (t));
		for (end = line; *end && *end != '\n'; end++) fputc ((*end & 127) < 32 ? '#' : *end & 127, report);
		fputc ('\n', report);
		if (*end) end++;
	}
	said[0] = 0;
}

void __real_SV_SendClientMessages (void);
void __wrap_SV_SendClientMessages (void)
{
	int i, k;
	float t = sv.time;
	if (report && (strcmp (map_now, sv.name) || t < last_s)) new_map (t, sv.protocol, svs.maxclients, sv.name);
	if (t != last_s) { memset (noted, 0, sizeof (noted)); paused = false; }
	else if (report && !paused) { paused = true; fprintf (report, "Z %08x\n", bits (t)); }
	for (i = 0; report && i < svs.maxclients; i++)
	{
		client_t *c = &svs.clients[i];
		entvars_t *v;
		int now = !c->active ? 0 : !c->spawned ? 1 : 2;
		if (noted[i] == now) continue;		/* players come and go in a pause too */
		noted[i] = now;
		if (now == 1) fprintf (report, "W %08x %d\n", bits (t), i);
		if (now != 2) continue;
		v = &c->edict->v;
		for (k = 1; k < MAX_MODELS && sv.model_precache[k]; k++)
			if (!strcmp (sv.model_precache[k], PR_GetString (v->weaponmodel))) break;
		if (k == MAX_MODELS || !sv.model_precache[k]) k = 0;
		fprintf (report, "S %08x %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d", bits (t), i, (int)v->frags, (int)v->health,
			(int)v->armorvalue, (int)v->items | ((int)pr_global_struct->serverflags << 28), (int)v->weapon, (int)v->currentammo,
			(int)v->ammo_shells, (int)v->ammo_nails, (int)v->ammo_rockets, (int)v->ammo_cells, k, (int)v->modelindex, (int)v->frame,
			(int)v->skin, (int)v->effects & ~EF_MUZZLEFLASH, (int)v->colormap);
		vec (v->origin);
		fprintf (report, " %08x %08x %d\n", bits (v->angles[0]), bits (v->angles[1]), (int)v->deadflag);
	}
	__real_SV_SendClientMessages ();
	for (i = 0; report && i < svs.maxclients; i++)
		tell_player (t, i, svs.clients[i].old_frags, svs.clients[i].colors, svs.clients[i].active ? svs.clients[i].name : "");
	if (report) note_console (t);
	last_s = t;
}

static void note_message (void)
{
	int i, k;
	float t = cl.mtime[0];
	if (!map_now[0]) new_map (t, cl.protocol, cl.maxclients, cl.mapname);
	if (t == last_c) return;
	last_c = t;
	heard = Sys_DoubleTime ();
	for (i = 0; i < cl.maxclients; i++) tell_player (t, i, cl.scores[i].frags, cl.scores[i].colors, cl.scores[i].name);
	fprintf (report, "C %08x %d %d %d %d %d %d %d %d %d %d %d\n", bits (t), cl.viewentity, cl.stats[STAT_HEALTH], cl.stats[STAT_ARMOR],
		cl.items, cl.stats[STAT_ACTIVEWEAPON], cl.stats[STAT_AMMO], cl.stats[STAT_SHELLS], cl.stats[STAT_NAILS], cl.stats[STAT_ROCKETS],
		cl.stats[STAT_CELLS], cl.stats[STAT_WEAPON]);
	for (i = 1; i <= cl.maxclients && i < cl.num_entities; i++)
	{
		entity_t *e = &cl_entities[i];
		if (e->msgtime != cl.mtime[0]) continue;
		for (k = 0; k < MAX_MODELS && cl.model_precache[k] != e->model; k++) ;
		fprintf (report, "E %08x %d %d %d %d %d %d", bits (t), i, e->model ? k : 0, e->frame, e->skinnum, e->effects & ~EF_MUZZLEFLASH,
			e->colormap == vid.colormap ? 0 : (int)(((byte *)e->colormap - cl.scores[0].translations) / sizeof (scoreboard_t)) + 1);
		vec (e->msg_origins[0]);
		fprintf (report, " %08x %08x\n", bits (e->msg_angles[0][0]), bits (e->msg_angles[0][1]));
	}
}

static void note_client (void)
{
	int i;
	if (cls.signon != SIGNONS) { map_now[0] = 0; return; }
	note_message ();
	fprintf (report, "F %.5f", realtime);
	for (i = 1; i <= cl.maxclients && i < cl.num_entities; i++)
	{
		if (!cl_entities[i].model) continue;
		fprintf (report, " %d", i);
		vec (cl_entities[i].origin);
	}
	fputc ('\n', report);
}

/* The player goes. */
static void leave (void)
{
	if (report && !serving && cls.state == ca_connected) fprintf (report, "Q %08x %d\n", bits (last_c), (int)((Sys_DoubleTime () - heard) * 1000));
}

/* Whether the script can go on after a line that waits, `gone` or `players N MAP`. */
static qboolean ready (const char *line)
{
	char map[64];
	int i, wanted, n = 0;
	if (!strcmp (line, "gone")) return cls.state != ca_connected;
	if (sscanf (line, "players %d %63s", &wanted, map) != 2) Sys_Error ("cannot read %s", line);
	if (serving)
		for (i = 0; i < svs.maxclients && !strcmp (sv.name, map); i++) n += svs.clients[i].active && svs.clients[i].spawned;
	else
		for (i = 0; i < cl.maxclients && cls.signon == SIGNONS && !strcmp (cl.mapname, map); i++)
			n += cl.scores[i].name[0] && strcmp (cl.scores[i].name, "unconnected");
	return n >= wanted;
}

/* Turns to the nearest player in sight. */
static void aim (void)
{
	int i;
	vec3_t d, to;
	float best = 1e9;
	if (cls.signon != SIGNONS) return;
	for (i = 1; i <= cl.maxclients && i < cl.num_entities; i++)
	{
		if (i == cl.viewentity || cl_entities[i].msgtime != cl.mtime[0] || !cl_entities[i].model) continue;
		VectorSubtract (cl_entities[i].msg_origins[0], cl_entities[cl.viewentity].msg_origins[0], d);
		if (VectorLength (d) < best) { best = VectorLength (d); VectorCopy (d, to); }
	}
	if (best > 1e8) return;
	cl.viewangles[PITCH] = -atan2 (to[2], sqrt (to[0] * to[0] + to[1] * to[1])) * 180 / M_PI;
	cl.viewangles[YAW] = atan2 (to[1], to[0]) * 180 / M_PI;
	cl.viewangles[ROLL] = 0;
}

/* ---- the program ---- */
static struct { double at; char text[250]; } script[20000];
static int	script_n, script_at;

static void read_script (const char *path)
{
	char line[300];
	int used;
	FILE *in = fopen (path, "r");
	if (!in) Sys_Error ("cannot read %s", path);
	while (fgets (line, sizeof (line), in) && script_n < 20000)
	{
		used = 0;
		if (sscanf (line, "%lf %n", &script[script_n].at, &used) != 1 || !used) continue;
		line[strcspn (line, "\r\n")] = 0;
		q_strlcpy (script[script_n++].text, line + used, sizeof (script[0].text));
	}
	fclose (in);
}
static const char *arg (const char *name, const char *otherwise)
{
	int i = COM_CheckParm (name);
	return i && i < com_argc - 1 ? com_argv[i + 1] : otherwise;
}

int main (int argc, char **argv)
{
	static quakeparms_t parms;
	static byte heap[512 << 20] __attribute__ ((aligned (64)));
	double limit, step, now, last, held = 0;
	int asked = -1;
	qboolean once, played = false;
	const char *s;

	setvbuf (stdout, NULL, _IOLBF, 0);
	host_parms = &parms;
	COM_InitArgv (argc, argv);
	speed = atof (arg ("-speed", "1"));
	begun = Sys_DoubleTime ();
	isDedicated = COM_CheckParm ("-dedicated") != 0;
	serving = isDedicated || COM_CheckParm ("-listen");
	once = COM_CheckParm ("-once") != 0;
	parms.argc = argc;
	parms.argv = argv;
	parms.basedir = parms.userdir = arg ("-basedir", ".");
	parms.memsize = sizeof (heap);
	parms.membase = heap;
	if ((s = arg ("-report", NULL)))
	{
		if (!(file = fopen (s, "w"))) Sys_Error ("cannot write %s", s);
		report = open_memstream (&turn, &turn_size);
	}
	if ((s = arg ("-script", NULL))) read_script (s);
	srand (atoi (arg ("-seed", "1")));
	limit = atof (arg ("-time", "10"));
	step = 1.0 / atof (arg ("-fps", "72"));
	Sys_Init ();
	Host_Init ();
	cls.demonum = -1;

	last = Sys_DoubleTime ();
	for (;;)
	{
		now = Sys_DoubleTime ();
		if (now - last >= step) end_turn (now - last);
		if (now >= limit + held && (script_at == script_n || script[script_at].at > limit)) break;
		if (now - last < step) { usleep (1 + (step - (now - last)) / speed * 1e6); continue; }
		for (; script_at < script_n && script[script_at].at + held <= now; script_at++)
		{
			s = script[script_at].text;
			if (!strcmp (s, "gone") || !strncmp (s, "players ", 8))
			{
				/* What the script said before has to be done: a frame has run since. */
				if (held < 30 && (asked == host_framecount || !ready (s))) { held = now - script[script_at].at; break; }
				continue;
			}
			if (!strcmp (s, "die") || !strcmp (s, "disconnect")) leave ();
			if (!strcmp (s, "die")) { Parity_Close (); _exit (0); }
			if (!strncmp (s, "hang ", 5)) { usleep (atof (s + 5) / speed * 1e6); continue; }
			if (!strncmp (s, "aim ", 4)) { aiming = strcmp (s, "aim 0") != 0; continue; }
			if (!strncmp (s, "say ", 4) && report && !isDedicated && cls.state == ca_connected)
				fprintf (report, "I %08x %s\n", bits (serving ? last_s : last_c), s + 4);
			Cbuf_AddText (va ("%s\n", s));
			asked = host_framecount;
		}
		if (aiming) aim ();
		Host_Frame (now - last);
		last = now;
		if (report && !serving) note_client ();
		if (cls.signon == SIGNONS) played = true;
		if (once && played && cls.state != ca_connected) break;
	}
	leave ();
	CL_Disconnect ();
	Host_ShutdownServer (false);
	Cmd_ExecuteString ("net_stats", src_command);
	Parity_Close ();
	return 0;
}
