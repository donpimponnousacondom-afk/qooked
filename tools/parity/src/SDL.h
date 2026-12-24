/* Not SDL: just enough names for QuakeSpasm to compile without a window, a sound card or input. */
#ifndef PARITY_SDL_H
#define PARITY_SDL_H
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#define SDLCALL
#define SDL_LIL_ENDIAN 1234
#define SDL_BIG_ENDIAN 4321
#define SDL_BYTEORDER SDL_LIL_ENDIAN
typedef uint8_t Uint8; typedef int8_t Sint8; typedef uint16_t Uint16; typedef int16_t Sint16;
typedef uint32_t Uint32; typedef int32_t Sint32; typedef uint64_t Uint64; typedef int64_t Sint64;
typedef FILE SDL_RWops;
#define RW_SEEK_SET SEEK_SET
#define RW_SEEK_END SEEK_END
#define SDL_RWFromFile(p, m) fopen(p, m)
#define SDL_RWclose(f) fclose(f)
#define SDL_RWread(f, b, s, n) fread(b, s, n, f)
#define SDL_RWtell(f) ((int)ftell(f))
static inline int SDL_RWseek (FILE *f, long o, int w) { fseek (f, o, w); return (int)ftell (f); }
#endif
