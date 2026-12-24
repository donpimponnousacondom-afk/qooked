/* Shared by parity.c (program, traces) and oracle.c (golden numbers of single functions). */
#ifndef PARITY_H
#define PARITY_H
#include "quakedef.h"

typedef unsigned long long u64;
#define FNV_START 0xcbf29ce484222325ull

u64 fnv (u64 h, const void *data, int n);
u64 fnv_i (u64 h, int v);
u64 fnv_s (u64 h, const char *s);		/* the text and one zero byte */
unsigned bits (float f);
u64 bits64 (double d);

extern unsigned int parity_seed;
int __wrap_rand (void);
const char *Parity_String (int num);		/* patch: pr_edict.c */
particle_t *Parity_Particles (void);		/* patch: r_part.c */
void Oracle_Init (void);
#endif
