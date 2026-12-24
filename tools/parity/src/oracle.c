/* Golden numbers of single functions: `oracle <folder>` runs them on the current map and writes small binary files (little
   endian, no header, layout in docs/parity.md). `oracle_edicts <file>` writes all globals and entities as a saved game would. */
#include "parity.h"

extern vec3_t	lightcolor;
int SV_HullPointContents (hull_t *hull, int num, vec3_t p);
byte *SV_FatPVS (vec3_t org, qmodel_t *worldmodel);

static unsigned	seed;		/* its own, so that the game does not change */
static FILE	*f;

static int rnd (void) { seed = seed * 1103515245u + 12345u; return (seed >> 16) & 0x7fff; }
static float between (float a, float b) { return a + (b - a) * (rnd () / 32767.0f); }
static void w (const void *p, int n) { fwrite (p, n, 1, f); }
static void wf (float x) { w (&x, 4); }
static void wi (int x) { w (&x, 4); }
static void wb (int x) { signed char c = x; w (&c, 1); }
static void wv (const float *v) { w (v, 12); }

static void start (const char *dir, const char *name)
{
	char path[1024];
	q_snprintf (path, sizeof (path), "%s/%s", dir, name);
	f = fopen (path, "wb");
	if (!f) Sys_Error ("cannot write %s", path);
	seed = 12345;
}

/* a point in the map, three times out of four not inside a wall */
static void point (vec3_t p)
{
	qmodel_t *m = sv.worldmodel;
	int i, tries = rnd () & 3 ? 200 : 1;
	do
		for (i = 0; i < 3; i++) p[i] = between (m->mins[i], m->maxs[i]);
	while (--tries > 0 && SV_HullPointContents (&m->hulls[0], 0, p) == CONTENTS_SOLID);
}

static void segment (int i, vec3_t a, vec3_t b)
{
	int k;
	float len = i % 5 == 0 ? 2048 : i % 5 == 1 ? 16 : 256;
	point (a);
	for (k = 0; k < 3; k++) b[k] = a[k] + between (-len, len);
	if (i % 7 == 0) b[0] = a[0], b[1] = a[1];		/* straight up or down */
	if (i % 11 == 0) { a[2] = (int)a[2]; b[2] = a[2]; }	/* level, at a whole height */
}

static void w_trace (trace_t *t)
{
	wf (t->fraction);
	wv (t->endpos);
	wv (t->plane.normal);
	wf (t->plane.dist);
	wb (t->allsolid | t->startsolid << 1 | t->inopen << 2 | t->inwater << 3);
}

static void Oracle_f (void)
{
	const char *dir = Cmd_Argv (1);
	vec3_t a, b, c, d;
	trace_t t;
	int i, j, n;
	static vec3_t box_min[3] = {{0, 0, 0}, {-16, -16, -24}, {-32, -32, -24}}, box_max[3] = {{0, 0, 0}, {16, 16, 32}, {32, 32, 64}};

	if (Cmd_Argc () != 2 || !sv.active) { Con_Printf ("oracle <folder>, with a map running\n"); return; }

	start (dir, "hulls.bin");
	for (i = 0; i < 20000; i++)
	{
		hull_t *h = &sv.worldmodel->hulls[i % 3];
		segment (i, a, b);
		memset (&t, 0, sizeof (t));
		t.fraction = 1;
		t.allsolid = true;
		VectorCopy (b, t.endpos);
		SV_RecursiveHullCheck (h, h->firstclipnode, 0, 1, a, b, &t);
		wv (a); wv (b); wb (i % 3); w_trace (&t);
	}
	fclose (f);

	start (dir, "moves.bin");
	for (i = 0; i < 6000; i++)
	{
		segment (i, a, b);
		if (i & 1)		/* start beside an entity, or nothing is ever hit */
		{
			edict_t *e = EDICT_NUM (1 + rnd () % (sv.num_edicts - 1));
			if (!e->free)
				for (j = 0; j < 3; j++)
				{
					float at = (e->v.absmin[j] + e->v.absmax[j]) * 0.5f;
					d[j] = b[j] - a[j];
					a[j] = at - d[j] * 0.25f;
					b[j] = a[j] + d[j];
				}
		}
		t = SV_Move (a, box_min[i % 3], box_max[i % 3], b, i / 3 % 3, EDICT_NUM (1));
		wv (a); wv (b); wb (i % 3); wb (i / 3 % 3); w_trace (&t);
		wi (t.ent ? NUM_FOR_EDICT (t.ent) : -1);
	}
	fclose (f);

	start (dir, "contents.bin");
	for (i = 0; i < 20000; i++)
	{
		point (a);
		wv (a);
		wb (SV_PointContents (a));
		wb (SV_TruePointContents (a));
		for (j = 1; j < 3; j++) wb (SV_HullPointContents (&sv.worldmodel->hulls[j], sv.worldmodel->hulls[j].firstclipnode, a));
	}
	fclose (f);

	start (dir, "fatpvs.bin");
	for (i = 0; i < 1000; i++)
	{
		byte *pvs;
		int bytes = (sv.worldmodel->numleafs + 7) >> 3, count = 0;
		point (a);
		pvs = SV_FatPVS (a, sv.worldmodel);
		for (j = 0; j < bytes * 8; j++) count += pvs[j >> 3] >> (j & 7) & 1;
		wv (a);
		wi (Mod_PointInLeaf (a, sv.worldmodel) - sv.worldmodel->leafs);
		wi (count);
		{ u64 h = fnv (FNV_START, pvs, bytes); w (&h, 8); }
	}
	fclose (f);

	if (cl.worldmodel)
	{
		start (dir, "light.bin");
		for (i = 0; i < 64; i++) wi (d_lightstylevalue[i]);
		for (i = 0; i < 4000; i++)
		{
			point (a);
			n = R_LightPoint (a);
			wv (a); wi (n); wv (lightcolor);
		}
		fclose (f);
	}

	start (dir, "anglevectors.bin");
	for (i = 0; i < 4000; i++)
	{
		for (j = 0; j < 3; j++)
			a[j] = i % 4 == 0 ? (rnd () % 17 - 8) * 45 : i % 4 == 1 ? (rnd () & 255) * (360.0 / 256) : between (-360, 360);
		AngleVectors (a, b, c, d);
		wv (a); wv (b); wv (c); wv (d);
	}
	fclose (f);

	start (dir, "vectoangles.bin");
	for (i = 0; i < 4000; i++)
	{
		float saved[8];
		memcpy (saved, &pr_globals[OFS_RETURN], sizeof (saved));
		for (j = 0; j < 3; j++) a[j] = i % 2 ? rnd () % 5 - 2 : between (-1000, 1000);
		memcpy (G_VECTOR (OFS_PARM0), a, 12);
		pr_builtins[51] ();
		memcpy (b, G_VECTOR (OFS_RETURN), 12);
		memcpy (&pr_globals[OFS_RETURN], saved, sizeof (saved));
		wv (a); wv (b);
		VectorCopy (a, c);
		wf (VectorNormalize (c));
		wv (c);
		wf (anglemod (a[0]));
	}
	fclose (f);

	start (dir, "floats.txt");
	for (i = 0; i < 2000; i++)
	{
		float x = i % 5 == 0 ? (rnd () - 16384) / 8.0f : i % 5 == 1 ? (rnd () - 16384) / 20.0f : i % 5 == 2 ? between (-5000, 5000) :
			i % 5 == 3 ? between (-1, 1) : between (-1, 1) * 1e9f;
		if (i < 40) x = i * 0.05f - 1;
		fprintf (f, "%08x|%5.1f|%f|%g|%d\n", bits (x), x, x, x, (int)x);
	}
	fclose (f);
	Con_Printf ("oracle: written to %s\n", dir);
}

static void Edicts_f (void)
{
	int i;
	if (Cmd_Argc () != 2 || !sv.active) { Con_Printf ("oracle_edicts <file>, with a map running\n"); return; }
	f = fopen (Cmd_Argv (1), "wb");
	if (!f) Sys_Error ("cannot write %s", Cmd_Argv (1));
	fprintf (f, "%f\n", sv.time);
	ED_WriteGlobals (f);
	for (i = 0; i < sv.num_edicts; i++) ED_Write (f, EDICT_NUM (i));
	fclose (f);
}

void Oracle_Init (void)
{
	Cmd_AddCommand ("oracle", Oracle_f);
	Cmd_AddCommand ("oracle_edicts", Edicts_f);
}
