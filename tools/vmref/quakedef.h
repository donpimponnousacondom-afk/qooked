/* Stands in for QuakeSpasm's quakedef.h, so that pr_exec.c and pr_edict.c compile without the rest of the engine. */
/* Definitions from QuakeSpasm, GPL-2.0-or-later. With NUMS an entity is a number, as in pkg/progs, not a byte offset. */
#ifndef QD_H
#define QD_H
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stdint.h>
#include <setjmp.h>
#include <math.h>
#include <time.h>
#define FUNC_NORETURN __attribute__((noreturn))
#define FUNC_PRINTF(a,b)
typedef unsigned char byte; typedef int qboolean;
#define true 1
#define false 0
#define Q_COUNTOF(x) (sizeof(x)/sizeof((x)[0]))
typedef float vec3_t[3];
extern vec3_t vec3_origin;
#define VectorCopy(a,b) ((b)[0]=(a)[0],(b)[1]=(a)[1],(b)[2]=(a)[2])
typedef struct link_s { struct link_s *prev,*next; } link_t;
typedef struct { vec3_t origin, angles; unsigned short modelindex, frame; unsigned char colormap, skin, alpha, scale; int effects; } entity_state_t;
#define ENTALPHA_DEFAULT 0
#define ENTALPHA_ZERO 1
#define ENTSCALE_DEFAULT 16
#define CLAMP(a,x,b) ((x)<(a)?(a):(x)>(b)?(b):(x))
#define Q_rint(x) ((x) > 0 ? (int)((x) + 0.5) : (int)((x) - 0.5))
#define ENTALPHA_ENCODE(a)	(((a)==0)?ENTALPHA_DEFAULT:Q_rint(CLAMP(1.0f,(a)*254.0f+1,255.0f)))
#define ENTALPHA_TOSAVE(a)	(((a)==ENTALPHA_DEFAULT)?0.0f:(((a)==ENTALPHA_ZERO)?-1.0f:((float)(a)-1)/(254)))
#define EF_QEX_QUADLIGHT 16
#define EF_QEX_PENTALIGHT 32
#define EF_QEX_CANDLELIGHT 64
#define PROGHEADER_CRC 5927
#define SPAWNFLAG_NOT_EASY 256
#define SPAWNFLAG_NOT_MEDIUM 512
#define SPAWNFLAG_NOT_HARD 1024
#define SPAWNFLAG_NOT_DEATHMATCH 2048
#define MOVETYPE_STEP 4
#include "progs.h"
#ifdef NUMS
#undef EDICT_TO_PROG
#undef PROG_TO_EDICT
#define EDICT_TO_PROG(e) ((int)(((byte *)(e) - (byte *)sv.edicts)/pr_edict_size))
#define PROG_TO_EDICT(e) ((edict_t *)((byte *)sv.edicts + (long)(e)*pr_edict_size))
#endif
typedef enum {ss_loading, ss_active} server_state_t;
typedef struct { qboolean active; double time; int num_edicts, max_edicts; edict_t *edicts; server_state_t state; qboolean nomonsters; } server_t;
extern server_t sv; typedef struct {int maxclients;} svs_t; extern svs_t svs;
typedef struct cvar_s { const char *name, *string; int flags; float value; } cvar_t;
#define CVAR_NONE 0
#define CVAR_ARCHIVE 1
extern cvar_t deathmatch; extern int current_skill;
extern char com_token[1024]; extern int com_filesize;
typedef enum {CPE_NOTRUNC, CPE_ALLOWTRUNC} cpe_mode;
const char *COM_Parse(const char*); const char *COM_ParseEx(const char*,cpe_mode);
void Con_Printf(const char*,...); void FUNC_NORETURN Host_Error(const char*,...);
#define Con_SafePrintf Con_Printf
#define Con_DPrintf(...) Con_Printf(__VA_ARGS__)
#define Con_DPrintf2(...) ((void)0)
#define Con_DWarning Con_Printf
#define Con_Warning Con_Printf
#define q_snprintf snprintf
#define q_vsnprintf vsnprintf
#define Q_atof atof
#define Q_atoi atoi
#define Q_strncmp strncmp
#define LittleLong(x) (x)
#define LittleShort(x) (x)
size_t q_strlcpy(char*,const char*,size_t);
#define Z_Free free
#define Z_Realloc realloc
#define Hunk_AllocName(s,n) calloc(1,s)
void CRC_Init(unsigned short*); void CRC_ProcessByte(unsigned short*,byte);
byte *COM_LoadHunkFile(const char*,void*);
void PR_Reset(void);
#define SV_UnlinkEdict(e) ((void)0)
#define SV_ReserveSignonSpace(n) ((void)0)
#define Cmd_AddCommand(a,b) ((void)b)
#define Cvar_RegisterVariable(a) ((void)a)
#define Cvar_SetCallback(a,b) ((void)b)
#define Cmd_Argv(i) "0"
extern jmp_buf host_jmp; extern char host_err[1024]; extern int echo;
#endif
