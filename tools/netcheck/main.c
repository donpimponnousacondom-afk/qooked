/* The other end of `qooked.netpeer` in app: QuakeSpasm's own network code with a small main around it.
 *   qs serve PORT     accepts one client
 *   qs join HOST      connects to a server
 * Both sides send 40 reliable messages of up to 60000 bytes and unreliable ones in between, and
 * check every byte of what they get. Exit code 0: everything arrived once and in order. */
#include "q_stdinc.h"
#include "arch_def.h"
#include "net_sys.h"
#include "quakedef.h"
#include "net_defs.h"
#include <time.h>
#include <unistd.h>

#define COUNT 40

const char *__asan_default_options (void) { return "detect_leaks=0"; }

typeof (svs) svs;
typeof (sv) sv;
typeof (cls) cls;
typeof (pr_global_struct) pr_global_struct;
client_t *host_client;
int cmd_source, key_dest, m_state, m_return_state, modestate, com_argc;
char **com_argv;
qboolean safemode, m_return_onerror;
char m_return_reason[32];
static int read_at;
static const char *cmd_args[2] = {"", ""};

void Sys_Error (const char *fmt, ...) { va_list a; va_start (a, fmt); vprintf (fmt, a); va_end (a); puts (""); exit (2); }
void Con_Printf (const char *fmt, ...) { va_list a; va_start (a, fmt); vprintf (fmt, a); va_end (a); }
double Sys_DoubleTime (void) { struct timespec t; clock_gettime (CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec / 1e9; }
int COM_CheckParm (const char *p) { (void)p; return 0; }
int Cmd_Argc (void) { return 2; }
const char *Cmd_Argv (int i) { return cmd_args[i & 1]; }
static void (*test_f) (void), (*test2_f) (void), (*port_f) (void);
void Cmd_AddCommand (const char *name, void (*f) (void))
{
	if (!strcmp (name, "test")) test_f = f;
	if (!strcmp (name, "test2")) test2_f = f;
	if (!strcmp (name, "port")) port_f = f;
}
void Cmd_ForwardToServer (void) {}
void Cbuf_AddText (const char *s) { (void)s; }
void Cvar_Set (const char *n, const char *v) { (void)n; (void)v; }
void Cvar_RegisterVariable (cvar_t *v) { v->value = atof (v->string); }
cvar_t *Cvar_FindVarAfter (const char *name, unsigned flags) { (void)name; (void)flags; return NULL; }
void *Hunk_AllocName (int size, const char *name) { (void)name; return calloc (1, size); }
void SCR_UpdateScreen (void) {}
void IN_Deactivate (qboolean f) { (void)f; }
void SZ_Alloc (sizebuf_t *b, int size) { b->data = malloc (size); b->maxsize = size; b->cursize = 0; }
void SZ_Clear (sizebuf_t *b) { b->cursize = 0; }
void SZ_Write (sizebuf_t *b, const void *data, int n)
{
	if (n < 0 || b->cursize + n > b->maxsize) Sys_Error ("SZ_Write: overflow");
	memcpy (b->data + b->cursize, data, n);
	b->cursize += n;
}
void MSG_WriteByte (sizebuf_t *b, int c) { byte x = c; SZ_Write (b, &x, 1); }
void MSG_WriteLong (sizebuf_t *b, int c) { SZ_Write (b, &c, 4); }
void MSG_WriteString (sizebuf_t *b, const char *s) { SZ_Write (b, s, strlen (s) + 1); }
void MSG_BeginReading (void) { read_at = 0; }
int MSG_ReadByte (void) { return read_at < net_message.cursize ? net_message.data[read_at++] : -1; }
int MSG_ReadLong (void)
{
	int v;
	if (read_at + 4 > net_message.cursize) return -1;
	memcpy (&v, net_message.data + read_at, 4);
	read_at += 4;
	return v;
}
const char *MSG_ReadString (void)
{
	static char s[2048];
	int n = 0, c;
	while (n < 2047 && (c = MSG_ReadByte ()) > 0) s[n++] = c;
	s[n] = 0;
	return s;
}

net_landriver_t net_landrivers[1];
const int net_numlandrivers = 1;
net_driver_t net_drivers[2];
const int net_numdrivers = 2;
#include "net_dgrm.h"
#include "net_udp.h"

static int loop_init (void) { return -1; }

static int size_of (unsigned i) { return 4 + (i * 2991) % 60000; }
static byte byte_of (unsigned v, unsigned i) { return i < 4 ? v >> (8 * i) : v * 7 + i * 13; }
static void fill (sizebuf_t *b, unsigned v, int size)
{
	b->cursize = size;
	for (int i = 0; i < size; i++) b->data[i] = byte_of (v, i);
}

int main (int argc, char **argv)
{
	qsocket_t *s = NULL;
	sizebuf_t out;
	unsigned sent = 0, got = 0, loose_sent = 0, loose = 0;
	static client_t clients[4];
	double end;

	if (argc != 3) { puts ("usage: qs serve PORT | qs join HOST"); return 64; }
	setvbuf (stdout, NULL, _IOLBF, 0);
	net_landrivers[0] = (net_landriver_t){"UDP", false, 0, UDP_Init, UDP_Shutdown, UDP_Listen, UDP_OpenSocket, UDP_CloseSocket,
		UDP_Connect, UDP_CheckNewConnections, UDP_Read, UDP_Write, UDP_Broadcast, UDP_AddrToString, UDP_StringToAddr,
		UDP_GetSocketAddr, UDP_GetNameFromAddr, UDP_GetAddrFromName, UDP_AddrCompare, UDP_GetSocketPort, UDP_SetSocketPort};
	net_drivers[0] = (net_driver_t){.name = "Loopback", .Init = loop_init};
	net_drivers[1] = (net_driver_t){"Datagram", false, Datagram_Init, Datagram_Listen, Datagram_SearchForHosts, Datagram_Connect,
		Datagram_CheckNewConnections, Datagram_GetMessage, Datagram_SendMessage, Datagram_SendUnreliableMessage,
		Datagram_CanSendMessage, Datagram_CanSendUnreliableMessage, Datagram_Close, Datagram_Shutdown};
	svs.maxclients = svs.maxclientslimit = 4;
	svs.clients = clients;
	cls.state = strcmp (argv[1], "serve") ? ca_disconnected : ca_dedicated;
	strcpy (sv.name, "qsmap");
	if (cls.state == ca_dedicated) net_hostport = atoi (argv[2]);
	{
		extern int DEFAULTnet_hostport;
		if (cls.state == ca_dedicated) DEFAULTnet_hostport = net_hostport;
	}
	NET_Init ();
	SZ_Alloc (&out, NET_MAXMESSAGE);
	end = Sys_DoubleTime () + 20;
	if (cls.state == ca_dedicated)
	{
		sv.active = true;
		while (!s && Sys_DoubleTime () < end) { s = NET_CheckNewConnections (); usleep (1000); }
	}
	else
	{
		cmd_args[1] = argv[2];
		test_f ();
		test2_f ();
		for (int i = 0; i < 100; i++) { NET_Poll (); usleep (5000); }
		s = NET_Connect (argv[2]);
	}
	if (!s) { printf ("no connection: %s\n", m_return_reason); return 1; }
	printf ("connected: %s\n", NET_QSocketGetAddressString (s));

	/* After the last message, stay a little to acknowledge what the other side repeats. */
	double done = 0;
	while (Sys_DoubleTime () < end && (!done || Sys_DoubleTime () - done < 0.5))
	{
		int r;
		if (sent < COUNT && NET_CanSendMessage (s)) { fill (&out, sent, size_of (sent)); NET_SendMessage (s, &out); sent++; }
		fill (&out, loose_sent++, 300);
		NET_SendUnreliableMessage (s, &out);
		while ((r = NET_GetMessage (s)) > 0)
		{
			unsigned v = 0;
			if (net_message.cursize >= 4) memcpy (&v, net_message.data, 4);
			if (r == 1 && (v != got || net_message.cursize != size_of (got))) { printf ("wrong message %u for %u\n", v, got); return 1; }
			for (int i = 0; i < net_message.cursize; i++)
				if (net_message.data[i] != byte_of (v, i)) { printf ("wrong byte %d in %u\n", i, v); return 1; }
			if (r == 1) got++; else loose++;
		}
		if (r < 0) break;
		if (!done && got == COUNT && sent == COUNT && NET_CanSendMessage (s)) done = Sys_DoubleTime ();
		usleep (2000);
	}
	printf ("reliable: %u sent, %u received; unreliable: %u sent, %u received\n", sent, got, loose_sent, loose);
	return done && got == COUNT ? 0 : 1;
}
