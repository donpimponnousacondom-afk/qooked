/* The operating system, window, input and sound card of the reference build: files work, the rest does nothing. The clock is
   the game's own `realtime`. The function names and their contracts are those of QuakeSpasm's sys_sdl_unix.c, gl_vidsdl.c,
   in_sdl.c, snd_dma.c, bgmusic.c and cd_null.c. */
#include "quakedef.h"
#include "bgmusic.h"
#include <sys/stat.h>
#include <errno.h>

/* ---- files, clock, errors ---- */
qboolean isDedicated;
cvar_t sys_throttle = {"sys_throttle", "0.02", CVAR_ARCHIVE};
static FILE *handles[64];

static int opened (FILE *f)
{
	int i;
	for (i = 1; i < 64; i++)
		if (!handles[i]) { handles[i] = f; return i; }
	Sys_Error ("out of handles");
}
int Sys_FileOpenRead (const char *path, int *h)
{
	long size;
	FILE *f = fopen (path, "rb");
	if (!f) { *h = -1; return -1; }
	fseek (f, 0, SEEK_END); size = ftell (f); fseek (f, 0, SEEK_SET);
	*h = opened (f);
	return size;
}
int Sys_FileOpenWrite (const char *path)
{
	FILE *f = fopen (path, "wb");
	if (!f) Sys_Error ("Error opening %s: %s", path, strerror (errno));
	return opened (f);
}
void Sys_FileClose (int h) { fclose (handles[h]); handles[h] = NULL; }
void Sys_FileSeek (int h, int at) { fseek (handles[h], at, SEEK_SET); }
int Sys_FileRead (int h, void *to, int n) { return fread (to, 1, n, handles[h]); }
int Sys_FileWrite (int h, const void *from, int n) { return fwrite (from, 1, n, handles[h]); }
int Sys_FileType (const char *path)
{
	struct stat st;
	if (stat (path, &st)) return FS_ENT_NONE;
	return S_ISDIR (st.st_mode) ? FS_ENT_DIRECTORY : S_ISREG (st.st_mode) ? FS_ENT_FILE : FS_ENT_NONE;
}
void Sys_mkdir (const char *path) { if (mkdir (path, 0777) && errno != EEXIST) Sys_Error ("cannot create %s", path); }
void Sys_Init (void) { host_parms->numcpus = 1; host_parms->userdir = host_parms->basedir; }

void Parity_Close (void);
void Sys_Error (const char *error, ...)
{
	va_list ap;
	fputs ("QUAKE ERROR: ", stderr);
	va_start (ap, error); vfprintf (stderr, error, ap); va_end (ap);
	fputs ("\n", stderr);
	Parity_Close ();
	exit (1);
}
void Sys_Printf (const char *fmt, ...)
{
	va_list ap;
	va_start (ap, fmt); vprintf (fmt, ap); va_end (ap);
}
void Sys_Quit (void) { Parity_Close (); exit (0); }
/* realtime, and a little more on every call so that no loop waits forever */
double Sys_DoubleTime (void) { static double calls; calls += 1e-9; return realtime + calls; }
void Sys_Sleep (unsigned long ms) {}
const char *Sys_ConsoleInput (void) { return NULL; }
void Sys_SendKeyEvents (void) {}

void PL_SetWindowIcon (void) {}
void PL_VID_Shutdown (void) {}
char *PL_GetClipboardData (void) { return NULL; }
void PL_ErrorDialog (const char *s) {}

/* ---- window ---- */
viddef_t	vid;
modestate_t	modestate = MS_WINDOWED;
qboolean	scr_skipupdate;
qboolean	gl_mtexable, gl_packed_pixels, gl_texture_env_combine, gl_texture_env_add, gl_swap_control, gl_anisotropy_able;
qboolean	gl_texture_NPOT = true, gl_vbo_able, gl_glsl_able, gl_glsl_gamma_able, gl_glsl_alias_able;
float		gl_max_anisotropy = 1;
GLint		gl_max_texture_units = 1;
int		gl_stencilbits = 8;
cvar_t		vid_gamma = {"gamma", "1", CVAR_ARCHIVE}, vid_contrast = {"contrast", "1", CVAR_ARCHIVE};

PFNGLMULTITEXCOORD2FARBPROC GL_MTexCoord2fFunc;
PFNGLACTIVETEXTUREARBPROC GL_SelectTextureFunc;
PFNGLCLIENTACTIVETEXTUREARBPROC GL_ClientActiveTextureFunc;
PFNGLBINDBUFFERARBPROC GL_BindBufferFunc;
PFNGLBUFFERDATAARBPROC GL_BufferDataFunc;
PFNGLBUFFERSUBDATAARBPROC GL_BufferSubDataFunc;
PFNGLDELETEBUFFERSARBPROC GL_DeleteBuffersFunc;
PFNGLGENBUFFERSARBPROC GL_GenBuffersFunc;
QS_PFNGLCREATESHADERPROC GL_CreateShaderFunc;
QS_PFNGLDELETESHADERPROC GL_DeleteShaderFunc;
QS_PFNGLDELETEPROGRAMPROC GL_DeleteProgramFunc;
QS_PFNGLSHADERSOURCEPROC GL_ShaderSourceFunc;
QS_PFNGLCOMPILESHADERPROC GL_CompileShaderFunc;
QS_PFNGLGETSHADERIVPROC GL_GetShaderivFunc;
QS_PFNGLGETSHADERINFOLOGPROC GL_GetShaderInfoLogFunc;
QS_PFNGLGETPROGRAMIVPROC GL_GetProgramivFunc;
QS_PFNGLGETPROGRAMINFOLOGPROC GL_GetProgramInfoLogFunc;
QS_PFNGLCREATEPROGRAMPROC GL_CreateProgramFunc;
QS_PFNGLATTACHSHADERPROC GL_AttachShaderFunc;
QS_PFNGLLINKPROGRAMPROC GL_LinkProgramFunc;
QS_PFNGLBINDATTRIBLOCATIONFUNC GL_BindAttribLocationFunc;
QS_PFNGLUSEPROGRAMPROC GL_UseProgramFunc;
QS_PFNGLGETATTRIBLOCATIONPROC GL_GetAttribLocationFunc;
QS_PFNGLVERTEXATTRIBPOINTERPROC GL_VertexAttribPointerFunc;
QS_PFNGLENABLEVERTEXATTRIBARRAYPROC GL_EnableVertexAttribArrayFunc;
QS_PFNGLDISABLEVERTEXATTRIBARRAYPROC GL_DisableVertexAttribArrayFunc;
QS_PFNGLGETUNIFORMLOCATIONPROC GL_GetUniformLocationFunc;
QS_PFNGLUNIFORM1IPROC GL_Uniform1iFunc;
QS_PFNGLUNIFORM1FPROC GL_Uniform1fFunc;
QS_PFNGLUNIFORM3FPROC GL_Uniform3fFunc;
QS_PFNGLUNIFORM4FPROC GL_Uniform4fFunc;
QS_PFNGENERATEMIPMAP GL_GenerateMipmap;


void Parity_Commands (void);
void VID_Init (void)
{
	Parity_Commands ();
	Cvar_RegisterVariable (&vid_gamma);
	Cvar_RegisterVariable (&vid_contrast);
	vid.width = vid.conwidth = 800;
	vid.height = vid.conheight = 600;
	vid.numpages = 2;
	vid.rowbytes = vid.conrowbytes = 800;
	vid.aspect = 4.0 / 3.0;
	vid.colormap = host_colormap;
	vid.fullbright = 256 - LittleLong (*((int *)vid.colormap + 2048));
	vid.recalc_refdef = 1;
}
void VID_Shutdown (void) {}
void VID_Toggle (void) {}
void VID_SyncCvars (void) {}
void VID_Lock (void) {}
void *VID_GetWindow (void) { return NULL; }
qboolean VID_HasMouseOrInputFocus (void) { return true; }
qboolean VID_IsMinimized (void) { return false; }
void GL_BeginRendering (int *x, int *y, int *w, int *h) { *x = *y = 0; *w = vid.width; *h = vid.height; }
void GL_EndRendering (void) {}

/* ---- input ---- */
void IN_Init (void) {}
void IN_Shutdown (void) {}
void IN_Commands (void) {}
void IN_Move (usercmd_t *cmd) {}
void IN_ClearStates (void) {}
void IN_Activate (void) {}
void IN_Deactivate (qboolean free_cursor) {}
void IN_MouseMotion (int dx, int dy) {}
void IN_SendKeyEvents (void) {}
void IN_UpdateInputMode (void) {}

/* ---- sound: nothing is mixed; parity.c writes down what starts ---- */
cvar_t	bgmvolume = {"bgmvolume", "1", CVAR_ARCHIVE}, sfxvolume = {"volume", "0.7", CVAR_ARCHIVE};
cvar_t	bgm_extmusic = {"bgm_extmusic", "1", CVAR_ARCHIVE};
qboolean bgmloop;
void Parity_Sound (const char *kind, const char *name, int ent, int chan, const float *org, float vol, float atten);
static sfx_t	known[MAX_SOUNDS * 2];
static int	num_known;

void S_Init (void) { Cvar_RegisterVariable (&bgmvolume); Cvar_RegisterVariable (&sfxvolume); }
void S_Startup (void) {}
void S_Shutdown (void) {}
sfx_t *S_PrecacheSound (const char *name)
{
	int i;
	for (i = 0; i < num_known; i++)
		if (!strcmp (known[i].name, name)) return &known[i];
	if (num_known == MAX_SOUNDS * 2) Sys_Error ("too many sounds");
	q_strlcpy (known[num_known].name, name, sizeof (known[0].name));
	return &known[num_known++];
}
void S_StartSound (int ent, int chan, sfx_t *sfx, vec3_t org, float vol, float atten)
{
	if (sfx) Parity_Sound ("start", sfx->name, ent, chan, org, vol, atten);
}
void S_StaticSound (sfx_t *sfx, vec3_t org, float vol, float atten)
{
	if (sfx) Parity_Sound ("static", sfx->name, 0, 0, org, vol, atten);
}
void S_StopSound (int ent, int chan) { Parity_Sound ("stop", "-", ent, chan, vec3_origin, 0, 0); }
void S_StopAllSounds (qboolean clear) {}
void S_LocalSound (const char *name) { Parity_Sound ("local", name, 0, 0, vec3_origin, 1, 0); }
void S_ClearBuffer (void) {}
void S_ExtraUpdate (void) {}
void S_BlockSound (void) {}
void S_UnblockSound (void) {}
void S_TouchSound (const char *s) {}
void S_ClearPrecache (void) {}
void S_BeginPrecaching (void) {}
void S_EndPrecaching (void) {}

qboolean BGM_Init (void) { Cvar_RegisterVariable (&bgm_extmusic); return true; }
void BGM_Shutdown (void) {}
void BGM_Play (const char *f) {}
void BGM_PlayCDtrack (byte track, qboolean loop) { char t[8]; sprintf (t, "%d", track); Parity_Sound ("music", t, 0, 0, vec3_origin, 0, 0); }
void BGM_Stop (void) {}
void BGM_Update (void) {}
void BGM_Pause (void) {}
void BGM_Resume (void) {}
int CDAudio_Init (void) { return -1; }
int CDAudio_Play (byte track, qboolean loop) { return -1; }
void CDAudio_Stop (void) {}
void CDAudio_Pause (void) {}
void CDAudio_Resume (void) {}
void CDAudio_Shutdown (void) {}
void CDAudio_Update (void) {}
