// Runs QuakeSpasm's own world.c, sv_phys.c and sv_move.c on a map with made-up entities and prints hashes of what comes out.
// pkg/sv/src/world_ref_tests.blood does the same with the port and compares. See build.sh.
// Copyright (C) 1996-2001 Id Software, Inc. and others for the loader parts; GPL-2.0-or-later.
#include "quakedef.h"
#include <stdarg.h>
#include <time.h>

server_t sv;
server_static_t svs;
client_t *host_client;
edict_t *sv_player;
double host_frametime;
globalvars_t *pr_global_struct;
float *pr_globals;
int pr_edict_size;
static globalvars_t globals;
static client_t clients[4];
static int with_gravity;

// ---- what the three files call
static unsigned seed = 1;
int q_rand (void) { seed = seed * 1103515245u + 12345u; return (seed >> 16) & 0x7fff; }
static float unit (void) { return (float)q_rand () / 32767.0f; }
static char hunk[1 << 24];
static int hunk_at;
void *Hunk_Alloc (int size) { void *p = hunk + hunk_at; hunk_at += (size + 15) & ~15; memset (p, 0, size); return p; }
int Hunk_LowMark (void) { return hunk_at; }
void Hunk_FreeToLowMark (int mark) { hunk_at = mark; }
static int printed;
void Con_Printf (const char *fmt, ...) { printed++; }
static int hinted;
void Con_DPrintf (const char *fmt, ...) { hinted++; }
static void die (const char *e, va_list a) { vfprintf (stderr, e, a); fputc ('\n', stderr); exit (1); }
void Host_Error (const char *e, ...) { va_list a; va_start (a, e); die (e, a); }
void Sys_Error (const char *e, ...) { va_list a; va_start (a, e); die (e, a); }
const char *PR_GetString (int n) { return ""; }
static eval_t gravity;
eval_t *GetEdictFieldValue (edict_t *ed, const char *field) { gravity._float = 0.5f; return with_gravity && ((NUM_FOR_EDICT (ed) & 3) == 0) ? &gravity : NULL; }
edict_t *EDICT_NUM (int n) { return (edict_t *)((byte *)sv.edicts + n * pr_edict_size); }
int NUM_FOR_EDICT (edict_t *e) { return ((byte *)e - (byte *)sv.edicts) / pr_edict_size; }
static unsigned calls;
#define VANISH 100
// Function VANISH is SUB_Remove, all others do nothing.
void PR_ExecuteProgram (func_t f)
{
	edict_t *ed = PROG_TO_EDICT (pr_global_struct->self);
	calls++;
	if (f != VANISH) return;
	SV_UnlinkEdict (ed);	// ED_Free
	ed->free = true;
	ed->v.model = 0; ed->v.takedamage = 0; ed->v.modelindex = 0; ed->v.colormap = 0; ed->v.skin = 0; ed->v.frame = 0;
	VectorCopy (vec3_origin, ed->v.origin); VectorCopy (vec3_origin, ed->v.angles);
	ed->v.nextthink = -1; ed->v.solid = 0;
}
static unsigned sounds;
void SV_StartSound (edict_t *e, int channel, const char *sample, int volume, float atten) { sounds++; }
void ClearLink (link_t *l) { l->prev = l->next = l; }
void RemoveLink (link_t *l) { l->next->prev = l->prev; l->prev->next = l->next; }
void InsertLinkBefore (link_t *l, link_t *before)
{ l->next = before; l->prev = before->prev; l->prev->next = l; l->next->prev = l; }
void PF_changeyaw (void)	// pr_cmds.c
{
	edict_t *ent = PROG_TO_EDICT (pr_global_struct->self);
	float ideal, current, move, speed;
	current = anglemod (ent->v.angles[1]);
	ideal = ent->v.ideal_yaw;
	speed = ent->v.yaw_speed;
	if (current == ideal) return;
	move = ideal - current;
	if (ideal > current) { if (move >= 180) move = move - 360; }
	else { if (move <= -180) move = move + 360; }
	if (move > 0) { if (move > speed) move = speed; }
	else { if (move < -speed) move = -speed; }
	ent->v.angles[1] = anglemod (current + move);
}

// ---- a map (BSP29), after gl_model.c
static byte *file;
static qmodel_t *mods;
static void *lump (int n, int *len) { dheader_t *h = (dheader_t *)file; *len = h->lumps[n].filelen; return file + h->lumps[n].fileofs; }
static void load (const char *name)
{
	int len, i, j, n;
	FILE *f = fopen (name, "rb");
	if (!f) Sys_Error ("no %s", name);
	fseek (f, 0, SEEK_END); len = ftell (f); rewind (f);
	file = malloc (len);
	if (fread (file, 1, len, f) != (size_t)len) Sys_Error ("read");
	fclose (f);
	qmodel_t m;
	memset (&m, 0, sizeof m);
	m.type = mod_brush;
	dplane_t *dp = lump (LUMP_PLANES, &n); n /= sizeof *dp;
	m.numplanes = n; m.planes = calloc (n, sizeof (mplane_t));
	for (i = 0; i < n; i++)
	{
		for (j = 0; j < 3; j++) { m.planes[i].normal[j] = dp[i].normal[j]; if (dp[i].normal[j] < 0) m.planes[i].signbits |= 1 << j; }
		m.planes[i].dist = dp[i].dist; m.planes[i].type = dp[i].type;
	}
	dsleaf_t *dl = lump (LUMP_LEAFS, &n); n /= sizeof *dl;
	int nleafs = n;
	m.leafs = calloc (n, sizeof (mleaf_t));
	for (i = 0; i < n; i++)
	{
		m.leafs[i].contents = dl[i].contents;
		for (j = 0; j < 3; j++) { m.leafs[i].minmaxs[j] = dl[i].mins[j]; m.leafs[i].minmaxs[3 + j] = dl[i].maxs[j]; }
	}
	dsnode_t *dn = lump (LUMP_NODES, &n); n /= sizeof *dn;
	m.numnodes = n; m.nodes = calloc (n, sizeof (mnode_t));
	for (i = 0; i < n; i++)
	{
		m.nodes[i].plane = m.planes + dn[i].planenum;
		for (j = 0; j < 2; j++)
		{
			int p = (unsigned short)dn[i].children[j];
			m.nodes[i].children[j] = p < n ? m.nodes + p : (mnode_t *)(m.leafs + (65535 - p));
		}
	}
	dsclipnode_t *dc = lump (LUMP_CLIPNODES, &n); n /= sizeof *dc;
	m.numclipnodes = n; m.clipnodes = calloc (n, sizeof (mclipnode_t));
	for (i = 0; i < n; i++)
	{
		m.clipnodes[i].planenum = dc[i].planenum;
		for (j = 0; j < 2; j++)
		{
			int c = (unsigned short)dc[i].children[j];
			m.clipnodes[i].children[j] = c >= n ? c - 65536 : c;
		}
	}
	mclipnode_t *h0 = calloc (m.numnodes, sizeof *h0);
	for (i = 0; i < m.numnodes; i++)
	{
		h0[i].planenum = m.nodes[i].plane - m.planes;
		for (j = 0; j < 2; j++)
		{
			mnode_t *c = m.nodes[i].children[j];
			h0[i].children[j] = c->contents < 0 ? c->contents : c - m.nodes;
		}
	}
	for (i = 0; i < 4; i++) { m.hulls[i].planes = m.planes; m.hulls[i].clipnodes = i ? m.clipnodes : h0; m.hulls[i].lastclipnode = (i ? m.numclipnodes : m.numnodes) - 1; }
	VectorCopy (((vec3_t){-16, -16, -24}), m.hulls[1].clip_mins); VectorCopy (((vec3_t){16, 16, 32}), m.hulls[1].clip_maxs);
	VectorCopy (((vec3_t){-32, -32, -24}), m.hulls[2].clip_mins); VectorCopy (((vec3_t){32, 32, 64}), m.hulls[2].clip_maxs);
	dmodel_t *dm = lump (LUMP_MODELS, &n); n /= sizeof *dm;
	mods = calloc (n, sizeof *mods);
	for (i = 0; i < n; i++)
	{
		mods[i] = m; mods[i].numsubmodels = n; mods[i].numleafs = nleafs;
		for (j = 0; j < 4; j++) mods[i].hulls[j].firstclipnode = dm[i].headnode[j];
		for (j = 0; j < 3; j++) { mods[i].mins[j] = dm[i].mins[j] - 1; mods[i].maxs[j] = dm[i].maxs[j] + 1; }
		sv.models[i + 1] = &mods[i];
	}
	sv.worldmodel = &mods[0];
}

// ---- hashes
static unsigned long long hash;
static void h32 (unsigned x) { hash = (hash ^ x) * 1099511628211ull; }
// Every "not a number" counts as the same one: its sign depends on the order in which a compiler adds.
static unsigned one_nan (unsigned x) { return (x & 0x7fffffff) > 0x7f800000 ? 0x7fc00000 : x; }
static void hf (float f) { union { float f; unsigned u; } v; v.f = f; h32 (one_nan (v.u)); }
static void hv (float *v) { hf (v[0]); hf (v[1]); hf (v[2]); }
static void begin (void) { hash = 14695981039346656037ull; }
static void done (const char *name) { printf ("%s %016llx\n", name, hash); }
static void htrace (trace_t *t)
{
	h32 ((t->allsolid != 0) | (t->startsolid != 0) << 1 | (t->inopen != 0) << 2 | (t->inwater != 0) << 3);
	hf (t->fraction); hv (t->endpos); hv (t->plane.normal); hf (t->plane.dist);
	h32 (t->ent ? NUM_FOR_EDICT (t->ent) : 0xffffffff);
}
static void hents (void)
{
	int i, k;
	for (i = 0; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		int *c = (int *)&e->v;
		for (k = 0; k < (int)(sizeof (entvars_t) / 4); k++)
			h32 (k == 47 || k == 75 || k == 88 || k == 95 ? c[k] / pr_edict_size : k >= 42 && k <= 45 ? c[k] != 0 : one_nan (c[k]));
		h32 (e->num_leafs);
		for (k = 0; k < e->num_leafs; k++) h32 (e->leafnums[k]);
		h32 (e->sendinterval != 0);
	}
}

// ---- entities: the same in the Blood test
static const float SIZES[5][6] = {
	{0, 0, 0, 0, 0, 0}, {-16, -16, -24, 16, 16, 32}, {-32, -32, -24, 32, 32, 64}, {-1, -1, -1, 1, 1, 1}, {-8, -8, 0, 8, 8, 24}};
static void open_spot (float *out)
{
	int j;
	for (;;)
	{
		int hi = q_rand (), lo = q_rand ();
		mleaf_t *l = &mods[0].leafs[1 + (hi * 32768 + lo) % (mods[0].numleafs - 1)];
		if (l->contents == CONTENTS_SOLID) continue;
		for (j = 0; j < 3; j++) out[j] = l->minmaxs[j] + unit () * (l->minmaxs[3 + j] - l->minmaxs[j]);
		if (SV_TruePointContents (out) == CONTENTS_SOLID) continue;
		return;
	}
}
static void set_size (edict_t *e, int s)
{
	int j;
	for (j = 0; j < 3; j++) { e->v.mins[j] = SIZES[s][j]; e->v.maxs[j] = SIZES[s][3 + j]; e->v.size[j] = e->v.maxs[j] - e->v.mins[j]; }
}
static void place (edict_t *e)
{	// somewhere with room
	int t;
	for (t = 0; t < 40; t++) { open_spot (e->v.origin); if (!SV_TestEntityPosition (e)) return; }
}
static void setup (const char *map, int count)
{
	int i, j;
	char name[256];
	snprintf (name, sizeof name, "%s.bsp", map);
	seed = 1;
	memset (&sv, 0, sizeof sv);
	load (name);
	pr_edict_size = sizeof (edict_t);
	sv.max_edicts = 1024;
	sv.edicts = calloc (sv.max_edicts, pr_edict_size);
	sv.time = 1.0;
	pr_global_struct = &globals; pr_globals = (float *)&globals;
	memset (&globals, 0, sizeof globals);
	host_frametime = 1.0 / 64;
	svs.clients = clients; svs.maxclients = 1;
	memset (clients, 0, sizeof clients);
	clients[0].active = true; clients[0].edict = EDICT_NUM (1); sv_player = EDICT_NUM (1);
	edict_t *w = EDICT_NUM (0);
	w->v.solid = SOLID_BSP; w->v.movetype = MOVETYPE_PUSH; w->v.modelindex = 1;
	SV_ClearWorld ();
	int doors = mods[0].numsubmodels - 1;
	sv.num_edicts = 2 + doors + count;
	for (i = 1; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		if (i == 1)
		{	// the player
			e->v.movetype = MOVETYPE_WALK; e->v.solid = SOLID_SLIDEBOX; e->v.flags = FL_CLIENT; e->v.view_ofs[2] = 22; e->v.modelindex = 900;
			set_size (e, 1); place (e); VectorCopy (e->v.origin, e->v.oldorigin);
		}
		else if (i < 2 + doors)
		{
			qmodel_t *m = &mods[i - 1];
			e->v.movetype = MOVETYPE_PUSH; e->v.solid = i % 5 < 3 ? SOLID_TRIGGER : SOLID_BSP; e->v.modelindex = i; e->v.touch = i % 3; e->v.blocked = 1;
			VectorCopy (m->mins, e->v.mins); VectorCopy (m->maxs, e->v.maxs); VectorSubtract (m->maxs, m->mins, e->v.size);
		}
		else
		{
			int k = i % 8;
			static const int MT[8] = {MOVETYPE_TOSS, MOVETYPE_STEP, MOVETYPE_STEP, MOVETYPE_BOUNCE, MOVETYPE_FLYMISSILE, MOVETYPE_TOSS, MOVETYPE_STEP, MOVETYPE_FLY};
			static const int SO[8] = {SOLID_TRIGGER, SOLID_SLIDEBOX, SOLID_SLIDEBOX, SOLID_BBOX, SOLID_BBOX, SOLID_NOT, SOLID_BBOX, SOLID_SLIDEBOX};
			static const int SI[8] = {4, 1, 2, 3, 0, 1, 1, 4};
			static const int FL[8] = {FL_ITEM, FL_MONSTER, FL_MONSTER, 0, 0, 0, FL_MONSTER | FL_FLY, FL_MONSTER | FL_SWIM};
			e->v.movetype = MT[k]; e->v.solid = SO[k]; e->v.flags = FL[k]; e->v.touch = k == 5 ? 0 : 1; e->v.modelindex = 901;
			set_size (e, SI[k]); place (e);
			if (k == 4) e->v.owner = EDICT_TO_PROG (EDICT_NUM (i - 1));
		}
		SV_LinkEdict (e, false);
	}
}

static double now (void) { struct timespec t; clock_gettime (CLOCK_MONOTONIC, &t); return t.tv_sec * 1e9 + t.tv_nsec; }
static int hits, stuck, clean, inent;
static void moves (int n, int hashing, int kinds)
{
	int i, j;
	for (i = 0; i < n; i++)
	{
		vec3_t a, b;
		open_spot (a);
		for (j = 0; j < 3; j++) b[j] = a[j] + (unit () - 0.5f) * 1024.0f;
		int s = q_rand () % 5, kind = q_rand () % kinds, pass = q_rand () % sv.num_edicts;
		trace_t t = SV_Move (a, (float *)SIZES[s], (float *)SIZES[s] + 3, b, kind, EDICT_NUM (pass));
		hits += t.fraction < 1; stuck += t.startsolid != 0; clean += t.fraction < 1 && !t.startsolid; inent += t.ent && t.ent != sv.edicts;
		if (hashing) { htrace (&t); h32 (SV_PointContents (a)); h32 (SV_TruePointContents (b)); }
	}
}

static void speed (const char *map)
{	// the hull function alone, and whole moves
	static vec3_t a[4096], b[4096];
	int i, j, h, r;
	qboolean SV_RecursiveHullCheck (hull_t *hull, int num, float p1f, float p2f, vec3_t p1, vec3_t p2, trace_t *trace);
	setup (map, 64);
	for (i = 0; i < 4096; i++) { open_spot (a[i]); for (j = 0; j < 3; j++) b[i][j] = a[i][j] + (unit () - 0.5f) * 1024.0f; }
	for (h = 0; h < 3; h++)
	{
		double best = 1e30; float sum = 0;
		for (r = 0; r < 60; r++)
		{
			double t0 = now ();
			for (i = 0; i < 4096; i++)
			{
				trace_t t; memset (&t, 0, sizeof t); t.fraction = 1; t.allsolid = true;
				SV_RecursiveHullCheck (&mods[0].hulls[h], mods[0].hulls[h].firstclipnode, 0, 1, a[i], b[i], &t);
				sum += t.fraction;
			}
			t0 = (now () - t0) / 4096; if (t0 < best) best = t0;
		}
		printf ("speed %s hull %d: %.1f ns (%g)\n", map, h, best, sum / 60);
	}
	double best = 1e30; float sum = 0;
	for (r = 0; r < 60; r++)
	{
		double t0 = now ();
		for (i = 0; i < 4096; i++) { trace_t t = SV_Move (a[i], (float *)SIZES[i % 3], (float *)SIZES[i % 3] + 3, b[i], 0, EDICT_NUM (1)); sum += t.fraction; }
		t0 = (now () - t0) / 4096; if (t0 < best) best = t0;
	}
	printf ("speed %s SV_Move: %.1f ns (%g)\n", map, best, sum / 60);
}

static void run (const char *map, const char *label)
{
	int i, f;
	char name[64];
	setup (map, 64);
	begin (); hents (); snprintf (name, sizeof name, "%s linked", label); done (name);
	begin (); hits = stuck = clean = inent = 0; moves (20000, 1, 3); snprintf (name, sizeof name, "%s moves", label); done (name);
	printf ("# hits %d stuck %d clean hits %d on entities %d\n", hits, stuck, clean, inent);

	setup (map, 200);
	begin (); calls = sounds = 0;
	with_gravity = 1;
	for (i = 2; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		float scale = e->v.movetype == MOVETYPE_PUSH ? 100 : 600;
		if (e->v.movetype == MOVETYPE_STEP) scale = 100;
		e->v.velocity[0] = (unit () - 0.5f) * scale; e->v.velocity[1] = (unit () - 0.5f) * scale; e->v.velocity[2] = (unit () - 0.5f) * scale;
		e->v.avelocity[1] = 90; e->v.think = 1; e->v.nextthink = 1.0f + unit () * 4.0f;
	}
	for (f = 0; f < 400; f++)
	{
		edict_t *p = EDICT_NUM (1);
		if (f % 40 == 0)
		{	// the player runs somewhere and jumps
			p->v.velocity[0] = (unit () - 0.5f) * 800; p->v.velocity[1] = (unit () - 0.5f) * 800; p->v.velocity[2] = 200;
			p->v.v_angle[1] = unit () * 360;
		}
		if (f == 200) globals.force_retouch = 2;
		SV_Physics ();
		hents ();
	}
	hf (sv.time);
	snprintf (name, sizeof name, "%s physics", label); done (name);
	printf ("# calls %u sounds %u printed %d\n", calls, sounds, printed);

	// monsters look for the player
	begin ();
	setup (map, 64);
	for (i = 0; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		if (!((int)e->v.flags & FL_MONSTER)) continue;
		e->v.goalentity = e->v.enemy = EDICT_TO_PROG (EDICT_NUM (1)); e->v.yaw_speed = 20 + i % 3 * 90;
		int k; for (k = 0; k < 64; k++) SV_Physics ();
	}
	int moved = 0;
	for (f = 0; f < 200; f++)
		for (i = 0; i < sv.num_edicts; i++)
		{
			edict_t *e = EDICT_NUM (i);
			vec3_t was;
			if (!((int)e->v.flags & FL_MONSTER)) continue;
			if (f == 0) { h32 (SV_CheckBottom (e)); }
			globals.self = EDICT_TO_PROG (e);
			G_FLOAT (OFS_PARM0) = 8 + i % 4 * 4;
			VectorCopy (e->v.origin, was);
			SV_MoveToGoal ();
			moved += !VectorCompare (was, e->v.origin);
			hv (e->v.origin); hv (e->v.angles); hf (e->v.ideal_yaw); hf (e->v.flags);
		}
	snprintf (name, sizeof name, "%s walk", label); done (name);
	printf ("# moved %d\n", moved);
}

static void wild (const char *map, const char *label)
{	// what rarely happens: stuck players, water, every movetype, broken numbers, entities that vanish
	static const int MT[12] = {MOVETYPE_NONE, MOVETYPE_TOSS, MOVETYPE_FLY, MOVETYPE_NOCLIP, MOVETYPE_BOUNCE, MOVETYPE_WALK, MOVETYPE_WALK, MOVETYPE_WALK, MOVETYPE_WALK, MOVETYPE_WALK, MOVETYPE_WALK, MOVETYPE_WALK};
	extern cvar_t sv_nostep, sv_freezenonclients;
	int SV_movestep (edict_t *ent, vec3_t move, qboolean relink);
	int i, f, j;
	char name[64];
	const int count = 120;
	setup (map, count);
	begin ();
	with_gravity = 1;
	int first = sv.num_edicts - count;
	for (i = 2; i < sv.num_edicts; i++)
	{
		edict_t *e = EDICT_NUM (i);
		e->v.think = 1; e->v.nextthink = 1.0f + unit () * 4.0f; e->v.avelocity[1] = 90;
		if (i >= first && i % 11 == 0) e->v.movetype = MOVETYPE_NOCLIP;
		if (i >= first && i % 13 == 0) e->v.movetype = MOVETYPE_NONE;
	}
	for (f = 0; f < 600; f++)
	{
		edict_t *p = EDICT_NUM (1);
		if (f % 15 == 0)
		{
			vec3_t o;
			p->v.movetype = MT[q_rand () % 12];
			int wet = q_rand () & 1, tries = 0;
			do open_spot (o); while (wet && SV_PointContents (o) != CONTENTS_WATER && ++tries < 500);
			if (q_rand () % 3 == 0) o[2] -= 40;	// into the floor
			VectorCopy (o, p->v.origin);
			if (q_rand () & 1) open_spot (o);
			VectorCopy (o, p->v.oldorigin);
			for (j = 0; j < 3; j++) p->v.velocity[j] = (unit () - 0.5f) * 6000.0f;
			if (f % 150 == 0) p->v.velocity[0] = NAN;
			int fl = FL_CLIENT;
			if (q_rand () & 1) fl |= FL_ONGROUND;
			if (q_rand () % 4 == 0) fl |= FL_WATERJUMP;
			p->v.flags = fl;
			p->v.v_angle[1] = unit () * 360;
			sv_nostep.value = f % 60 == 45;
			sv_freezenonclients.value = f % 90 == 75;
		}
		edict_t *e = EDICT_NUM (first + q_rand () % count);
		open_spot (e->v.origin);
		e->v.flags = (int)e->v.flags & ~FL_ONGROUND;
		e->v.frame += 1;
		e->v.nextthink = (float)sv.time + unit () * 0.4f;
		for (j = 0; j < 3; j++) e->v.velocity[j] = (unit () - 0.5f) * 1000.0f;
		SV_LinkEdict (e, true);
		if (f == 300)
			for (i = first; i < sv.num_edicts; i += 17) { SV_UnlinkEdict (EDICT_NUM (i)); EDICT_NUM (i)->free = true; }
		SV_Physics ();
		for (i = first; i < sv.num_edicts; i++)
		{
			vec3_t m;
			e = EDICT_NUM (i);
			if (e->free || !((int)e->v.flags & FL_MONSTER)) continue;
			for (j = 0; j < 3; j++) m[j] = (unit () - 0.5f) * 40.0f;
			m[2] = 0;
			if ((i + f) % 7 == 0) e->v.flags = (int)e->v.flags | FL_PARTIALGROUND;
			e->v.enemy = (i + f) % 5 ? EDICT_TO_PROG (p) : 0;
			h32 (SV_movestep (e, m, 1));
		}
		hents ();
	}
	sv_nostep.value = sv_freezenonclients.value = 0;
	hf (sv.time);
	snprintf (name, sizeof name, "%s wild", label); done (name);
	printf ("# calls %u sounds %u printed %d\n", calls, sounds, printed);
}

static float odd_number (void)
{
	static const float N[16] = {0, -0.0f, 1, -1, NAN, INFINITY, -INFINITY, 3e9f, -3e9f, 1e10f, 1e38f, -1e38f, 1e-40f, 0.5f, 4096, 2147483648.0f};
	return N[q_rand () % 16];
}
static void make_player (int n)
{
	edict_t *e = EDICT_NUM (n);
	SV_UnlinkEdict (e);
	memset (&e->v, 0, sizeof e->v);
	e->v.movetype = MOVETYPE_WALK; e->v.solid = SOLID_SLIDEBOX; e->v.flags = FL_CLIENT; e->v.view_ofs[2] = 22; e->v.modelindex = 900; e->v.touch = 1; e->v.think = 1;
	set_size (e, 1); place (e); VectorCopy (e->v.origin, e->v.oldorigin);
	SV_LinkEdict (e, false);
	clients[n - 1].active = true; clients[n - 1].edict = e;
}
static void odd (const char *map, const char *label)
{	// three players, water that flows, and fields with numbers that no program should write
	// cells: angles, avelocity, velocity, flags, frame, nextthink, ltime, ideal_yaw, yaw_speed, watertype, waterlevel, v_angle, view_ofs, modelindex
	#define CELL(f) (int)(offsetof (entvars_t, f) / 4)
	static const int F[24] = {CELL (angles), CELL (angles) + 1, CELL (angles) + 2, CELL (avelocity), CELL (avelocity) + 1, CELL (velocity), CELL (velocity) + 1, CELL (velocity) + 2,
		CELL (flags), CELL (flags), CELL (flags), CELL (frame), CELL (nextthink), CELL (nextthink), CELL (ltime), CELL (ideal_yaw), CELL (ideal_yaw), CELL (yaw_speed),
		CELL (watertype), CELL (waterlevel), CELL (v_angle), CELL (v_angle) + 1, CELL (view_ofs) + 2, CELL (modelindex)};
	int i, f, j;
	char name[64];
	const int count = 120;
	setup (map, count);
	begin ();
	with_gravity = 1;
	calls = sounds = printed = hinted = 0;
	for (i = 0; i < mods[0].numnodes; i++)
		for (j = 0; j < 2; j++)
			if (mods[0].hulls[0].clipnodes[i].children[j] == CONTENTS_WATER) mods[0].hulls[0].clipnodes[i].children[j] = CONTENTS_CURRENT_0 - i % 6;
	svs.maxclients = 3;
	EDICT_NUM (1)->v.think = 1;
	make_player (2); make_player (3);
	int first = sv.num_edicts - count;
	for (i = 2; i < sv.num_edicts; i++) { EDICT_NUM (i)->v.think = 1; EDICT_NUM (i)->v.nextthink = 1.0f + unit () * 4.0f; }
	for (i = first; i < sv.num_edicts; i++)
	{	// some vanish when they think, some when they touch
		if (i % 5 == 1) EDICT_NUM (i)->v.think = VANISH;
		if (i % 7 == 4) EDICT_NUM (i)->v.touch = VANISH;
	}
	for (f = 0; f < 600; f++)
	{
		sv_player = EDICT_NUM (1 + f / 7 % 3);
		edict_t *p = EDICT_NUM (1 + f % 3);
		if (f % 10 < 3)
		{
			vec3_t o;
			int tries = 0;
			do open_spot (o); while (SV_TruePointContents (o) > CONTENTS_CURRENT_0 && ++tries < 100);
			VectorCopy (o, p->v.origin); VectorCopy (o, p->v.oldorigin);
			for (j = 0; j < 3; j++) p->v.velocity[j] = (unit () - 0.5f) * 1000.0f;
			p->v.v_angle[1] = unit () * 360;
			p->v.flags = q_rand () % 3 == 0 ? FL_CLIENT | FL_WATERJUMP : FL_CLIENT | FL_ONGROUND;
		}
		for (j = 0; j < 2; j++)
		{
			int n = q_rand () % (count + 3);
			edict_t *e = EDICT_NUM (n < 3 ? 1 + n : first + n - 3);
			int c = F[q_rand () % 24];
			float x = odd_number ();
			// A walk in a direction that is no number never ends in C: the loop in SV_RecursiveHullCheck goes on for ever.
			((float *)&e->v)[c] = c == CELL (ideal_yaw) && !isfinite (x) ? 3e9f : x;
		}
		SV_Physics ();
		for (i = first + f % 8; i < sv.num_edicts; i += 8)
		{
			edict_t *e = EDICT_NUM (i);
			if (e->free || !((int)e->v.flags & FL_MONSTER)) continue;
			e->v.goalentity = e->v.enemy = EDICT_TO_PROG (p); e->v.yaw_speed = 45;
			globals.self = EDICT_TO_PROG (e);
			G_FLOAT (OFS_PARM0) = 16;
			SV_MoveToGoal ();
		}
		hents ();
	}
	hf (sv.time);
	snprintf (name, sizeof name, "%s odd", label); done (name);
	int gone = 0;
	for (i = first; i < sv.num_edicts; i++) gone += EDICT_NUM (i)->free;
	printf ("# calls %u sounds %u printed %d hinted %d gone %d\n", calls, sounds, printed, hinted, gone);
}

static void trees (void)
{	// traces through trees that no map compiler would make: every line of SV_RecursiveHullCheck runs
	static mplane_t planes[32];
	static mclipnode_t nodes[32];
	qboolean SV_RecursiveHullCheck (hull_t *hull, int num, float p1f, float p2f, vec3_t p1, vec3_t p2, trace_t *trace);
	int n, i, j;
	hull_t h;
	memset (&h, 0, sizeof h);
	h.planes = planes; h.clipnodes = nodes; h.lastclipnode = 31;
	seed = 1; hinted = 0;
	begin ();
	for (n = 0; n < 1000; n++)
	{
		// Half of them so large that floats are coarser than DIST_EPSILON: only then a hit needs more than one step back.
		float scale = n % 2 ? 16384 : 1;
		for (i = 0; i < 32; i++)
		{
			int kind = q_rand () % 6;
			for (j = 0; j < 3; j++) planes[i].normal[j] = kind < 3 ? kind == j : (unit () - 0.5f) * 2.0f;
			planes[i].type = kind;
			planes[i].dist = (unit () - 0.5f) * 64.0f * scale;
			nodes[i].planenum = i;
			for (j = 0; j < 2; j++)
			{
				int c = i + 1 + q_rand () % 4, leaf = q_rand () % 4 == 0, what = q_rand () % 4;
				nodes[i].children[j] = c > 31 || leaf ? (what == 3 ? CONTENTS_SOLID : -1 - what) : c;
			}
		}
		for (i = 0; i < 400; i++)
		{
			vec3_t a, b;
			trace_t t;
			for (j = 0; j < 3; j++) { a[j] = (unit () - 0.5f) * 128.0f * scale; b[j] = (unit () - 0.5f) * 128.0f * scale; }
			memset (&t, 0, sizeof t); t.fraction = 1; t.allsolid = true; VectorCopy (b, t.endpos);
			h32 (SV_RecursiveHullCheck (&h, 0, 0, 1, a, b, &t));
			htrace (&t);
		}
	}
	done ("trees");
	printf ("# backed past 0: %d\n", hinted);
}

int main (int argc, char **argv)
{
	int i;
	extern cvar_t sv_gravity, sv_maxvelocity;	// nobody registers them here, which would fill in the values
	setvbuf (stdout, NULL, _IOLBF, 0);
	sv_gravity.value = 800;
	sv_maxvelocity.value = 2000;
	if (argc > 2 && !strcmp (argv[1], "speed")) { for (i = 2; i < argc; i++) speed (argv[i]); return 0; }
	trees ();
	for (i = 1; i < argc; i++)
	{
		const char *s = strrchr (argv[i], '/');
		s = s ? s + 1 : argv[i];
		run (argv[i], s); wild (argv[i], s); odd (argv[i], s);
	}
	return 0;
}
