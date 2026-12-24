// Just enough of QuakeSpasm's quakedef.h for world.c, sv_phys.c and sv_move.c without a window, sound or files.
// GPL-2.0-or-later, like the sources it is used with.
#ifndef QUAKEDEF_H
#define QUAKEDEF_H
#include "q_stdinc.h"
#include <float.h>
#define QUAKE_GAME
#define PITCH 0
#define YAW 1
#define ROLL 2
#define MAX_QPATH 64
#define DIST_EPSILON (0.03125)
#define MAX_MSGLEN 64000
#define MAX_DATAGRAM 64000
#define MAX_LIGHTSTYLES 64
#define MAX_MODELS 4096
#define MAX_SOUNDS 2048
#define MAX_DLIGHTS 64
typedef unsigned int GLuint;
typedef struct efrag_s efrag_t;
#include "common.h"
#include "bspfile.h"
#include "zone.h"
#include "mathlib.h"
#include "cvar.h"
#include "protocol.h"
#include "progs.h"
#include "server.h"
#include "gl_model.h"
#include "world.h"
extern double host_frametime;
void Con_Printf (const char *fmt, ...);
void Con_DPrintf (const char *fmt, ...);
void Host_Error (const char *error, ...);
void Sys_Error (const char *error, ...);
void *Hunk_Alloc (int size);
int Hunk_LowMark (void);
void Hunk_FreeToLowMark (int mark);
int q_rand (void);
#define rand q_rand
#endif
