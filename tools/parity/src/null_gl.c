/* OpenGL that draws nothing. The renderer runs, so everything it changes in the client still happens. */
#define N(f) void f (void) {}
N(glAlphaFunc) N(glBegin) N(glBindTexture) N(glBlendFunc) N(glClear) N(glClearColor) N(glColor3f) N(glColor3fv)
N(glColor4f) N(glColor4fv) N(glColor4ubv) N(glColor3ubv) N(glColor4ub) N(glColorMask) N(glCopyTexSubImage2D) N(glCullFace)
N(glDeleteTextures) N(glDepthFunc) N(glDepthMask) N(glDepthRange) N(glDisable) N(glDrawElements) N(glEnable) N(glEnd)
N(glFinish) N(glFogf) N(glFogfv) N(glFogi) N(glFrontFace) N(glFrustum) N(glGetTexImage) N(glHint) N(glLoadIdentity)
N(glMatrixMode) N(glMultMatrixf) N(glOrtho) N(glPixelStorei) N(glPolygonMode) N(glPolygonOffset) N(glPopMatrix)
N(glPushMatrix) N(glReadPixels) N(glRotatef) N(glScalef) N(glScissor) N(glShadeModel) N(glStencilFunc) N(glStencilOp)
N(glTexCoord2f) N(glTexEnvf) N(glTexEnvi) N(glTexImage2D) N(glTexParameterf) N(glTexParameteri) N(glTexSubImage2D)
N(glTranslatef) N(glVertex2f) N(glVertex3f) N(glVertex3fv) N(glViewport) N(glDrawArrays) N(glEnableClientState)
N(glDisableClientState) N(glVertexPointer) N(glTexCoordPointer) N(glColorPointer) N(glFlush) N(glDrawBuffer) N(glReadBuffer)

void glGenTextures (int n, unsigned int *t) { static unsigned int next = 1; while (n-- > 0) *t++ = next++; }
void glGetIntegerv (unsigned int what, int *v) { *v = 4096; }
void glGetFloatv (unsigned int what, float *v) { int i; for (i = 0; i < (what == 0x0BA6 || what == 0x0BA7 ? 16 : 1); i++) v[i] = 0; }
void glGetTexParameterfv (unsigned int a, unsigned int b, float *v) { *v = 0; }
const unsigned char *glGetString (unsigned int what) { return (const unsigned char *)""; }
unsigned int glGetError (void) { return 0; }
