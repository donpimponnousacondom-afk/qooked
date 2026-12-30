/* What the code that Blood makes for Windows asks for by the names of Microsoft's library, for programs linked with mingw-w64. */
  .text
  .globl __chkstk
/* The same function has another name there: it touches every page of a large piece of stack and changes no register. */
__chkstk:
  jmp ___chkstk_ms
  .data
  .globl _fltused
_fltused:
  .long 0x9875
