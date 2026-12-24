/* The little of quakedef.h that net_main.c, net_dgrm.c and net_udp.c need, for tools/netcheck. */
#ifndef NETCHECK_QUAKEDEF_H
#define NETCHECK_QUAKEDEF_H
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <stdarg.h>

#define MAX_QPATH 64
#define MAX_DATAGRAM 64000
#define MAX_SCOREBOARD 16
#define CVAR_NONE 0
#define CVAR_SERVERINFO 8

typedef struct { qboolean allowoverflow, overflowed; byte *data; int maxsize, cursize; } sizebuf_t;
typedef struct cvar_s { const char *name; const char *string; unsigned flags; float value; } cvar_t;
#include "net.h"

typedef struct { struct { float frags; } v; } edict_t;
typedef struct { qboolean active; char name[32]; int colors; edict_t *edict; struct qsocket_s *netconnection; } client_t;
extern struct { int maxclients, maxclientslimit; client_t *clients; } svs;
extern struct { qboolean active; char name[64]; } sv;
extern struct { int state; } cls;
extern struct { float deathmatch; } *pr_global_struct;
extern client_t *host_client;
enum { ca_dedicated, ca_disconnected, ca_connected };
enum { src_client, src_command };
enum { key_game, key_menu };
enum { MS_WINDOWED };
extern int cmd_source, key_dest, m_state, m_return_state, modestate, com_argc;
extern char **com_argv;
extern qboolean safemode;

#define Q_strcpy strcpy
#define Q_strcat strcat
#define Q_strcmp strcmp
#define Q_strlen (int)strlen
#define Q_strrchr strrchr
#define Q_strncpy strncpy
#define Q_memcpy memcpy
#define Q_atoi atoi
#define q_strcasecmp strcasecmp
#define q_snprintf snprintf
#define q_strlcpy(d, s, n) snprintf(d, n, "%s", s)
#define BigLong(x) ((int)__builtin_bswap32((unsigned)(x)))
void Con_Printf (const char *fmt, ...);
#define Con_SafePrintf Con_Printf
#define Con_DPrintf(...) ((void)0)
#define SV_ClientPrintf Con_Printf

void Sys_Error (const char *fmt, ...);
double Sys_DoubleTime (void);
int COM_CheckParm (const char *p);
int Cmd_Argc (void);
const char *Cmd_Argv (int i);
void Cmd_AddCommand (const char *name, void (*f) (void));
void Cmd_ForwardToServer (void);
void Cbuf_AddText (const char *s);
void Cvar_Set (const char *n, const char *v);
void Cvar_RegisterVariable (cvar_t *v);
cvar_t *Cvar_FindVarAfter (const char *name, unsigned flags);
void *Hunk_AllocName (int size, const char *name);
void SCR_UpdateScreen (void);
void IN_Deactivate (qboolean free_cursor);
void SZ_Alloc (sizebuf_t *b, int size);
void SZ_Clear (sizebuf_t *b);
void SZ_Write (sizebuf_t *b, const void *data, int n);
void MSG_WriteByte (sizebuf_t *b, int c);
void MSG_WriteLong (sizebuf_t *b, int c);
void MSG_WriteString (sizebuf_t *b, const char *s);
void MSG_BeginReading (void);
int MSG_ReadByte (void);
int MSG_ReadLong (void);
const char *MSG_ReadString (void);
#endif
