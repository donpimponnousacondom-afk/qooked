/* One player or server of a network game, made of QuakeSpasm's own code without window, sound and GPU. It takes the same options and
   script as app/src/mp.blood and writes the same report; the format is described there. tools/mpcheck.sh builds and runs it. */
#include "quakedef.h"
#include <time.h>
#include <unistd.h>
#include <signal.h>

static double	speed = 1, begun;
static FILE	*report;
static qboolean	smooth, aiming, serving;
static float	last_s = -1, last_c = -1;
static char	map_now[64];
static char	told[MAX_SCOREBOARD][80];

/* ---- what null_sys.c leaves to the program ---- */
double Sys_DoubleTime (void)
{
	struct timespec t;
	clock_gettime (CLOCK_MONOTONIC, &t);
	return (t.tv_sec + t.tv_nsec * 1e-9) * speed - begun;
}
void Sys_Sleep (unsigned long ms) { usleep (ms * 1000 / speed); }
void Parity_Commands (void) {}
void Parity_Close (void) { if (report) fclose (report); report = NULL; }
void S_Update (vec3_t origin, vec3_t forward, vec3_t right, vec3_t up) {}

static unsigned bits (float f) { unsigned u; memcpy (&u, &f, 4); return u; }
static void vec (const float *v) { fprintf (report, " %08x %08x %08x", bits (v[0]), bits (v[1]), bits (v[2])); }

void Parity_Sound (const char *kind, const char *name, int ent, int chan, const float *org, float vol, float atten)
{
	if (!report || cls.signon != SIGNONS || strcmp (kind, "start")) return;
	fprintf (report, "N %08x %d %d", bits (cl.mtime[0]), ent, chan);
	vec (org);
	fprintf (report, " %s\n", name);
}

/* ---- the report ---- */
static void tell_player (float t, int slot, int frags, int colors, const char *name)
{
	char line[80];
	if (*name) q_snprintf (line, sizeof (line), "%d %d %s", frags, colors, name); else strcpy (line, "-");
	if (!strcmp (line, told[slot])) return;
	strcpy (told[slot], line);
	fprintf (report, "P %08x %d %s\n", bits (t), slot, line);
}
static void new_map (float t, int protocol, int maxclients, const char *name)
{
	int i;
	q_strlcpy (map_now, name, sizeof (map_now));
	for (i = 0; i < MAX_SCOREBOARD; i++) strcpy (told[i], "-");
	fprintf (report, "M %08x %d %d %s\n", bits (t), protocol, maxclients, name);
}

void __real_SV_SendClientMessages (void);
void __wrap_SV_SendClientMessages (void)
{
	int i, k;
	float t = sv.time;
	if (report && (strcmp (map_now, sv.name) || t < last_s)) new_map (t, sv.protocol, svs.maxclients, sv.name);
	for (i = 0; report && t != last_s && i < svs.maxclients; i++)
	{
		client_t *c = &svs.clients[i];
		entvars_t *v;
		if (!c->active || !c->spawned) continue;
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
	for (i = 0; report && t != last_s && i < svs.maxclients; i++)
		tell_player (t, i, svs.clients[i].old_frags, svs.clients[i].colors, svs.clients[i].active ? svs.clients[i].name : "");
	last_s = t;
}

static void note_client (void)
{
	int i, k;
	float t = cl.mtime[0];
	if (cls.signon != SIGNONS) { map_now[0] = 0; return; }
	if (smooth)
		for (i = 1; i <= cl.maxclients && i < cl.num_entities; i++)
		{
			if (!cl_entities[i].model) continue;
			fprintf (report, "F %.5f %.5f %d", realtime, cl.time, i);
			vec (cl_entities[i].origin);
			fputc ('\n', report);
		}
	if (serving) return;
	if (!map_now[0]) new_map (t, cl.protocol, cl.maxclients, cl.mapname);
	if (t == last_c) return;
	last_c = t;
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
	double limit, step, now, last = 0;
	const char *s;

	setvbuf (stdout, NULL, _IOLBF, 0);
	host_parms = &parms;
	COM_InitArgv (argc, argv);
	speed = atof (arg ("-speed", "1"));
	begun = Sys_DoubleTime ();
	isDedicated = COM_CheckParm ("-dedicated") != 0;
	serving = isDedicated || COM_CheckParm ("-listen");
	smooth = COM_CheckParm ("-smooth") != 0;
	parms.argc = argc;
	parms.argv = argv;
	parms.basedir = parms.userdir = arg ("-basedir", ".");
	parms.memsize = sizeof (heap);
	parms.membase = heap;
	if ((s = arg ("-report", NULL)) && !(report = fopen (s, "w"))) Sys_Error ("cannot write %s", s);
	if ((s = arg ("-script", NULL))) read_script (s);
	srand (atoi (arg ("-seed", "1")));
	limit = atof (arg ("-time", "10"));
	step = 1.0 / atof (arg ("-fps", "72"));
	Sys_Init ();
	Host_Init ();
	cls.demonum = -1;

	while ((now = Sys_DoubleTime ()) < limit)
	{
		if (now - last < step) { usleep (1 + (step - (now - last)) / speed * 1e6); continue; }
		for (; script_at < script_n && script[script_at].at <= now; script_at++)
		{
			s = script[script_at].text;
			if (!strcmp (s, "die")) { Parity_Close (); _exit (0); }
			if (!strncmp (s, "hang ", 5)) { usleep (atof (s + 5) / speed * 1e6); continue; }
			if (!strncmp (s, "aim ", 4)) { aiming = strcmp (s, "aim 0") != 0; continue; }
			Cbuf_AddText (va ("%s\n", s));
		}
		if (aiming) aim ();
		Host_Frame (now - last);
		last = now;
		if (report && !isDedicated) note_client ();
	}
	CL_Disconnect ();
	Host_ShutdownServer (false);
	Cmd_ExecuteString ("net_stats", src_command);
	Parity_Close ();
	return 0;
}
