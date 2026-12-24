// What the post passes remember from frame to frame, on the GPU. post.blood knows the order.
#define BINS 64
#define LOG_MIN -14.0
#define LOG_MAX 6.0
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer PostState {
  float exposure;     // the eye's own part, without r_exposure
  float level;        // log2 of the brightness it is used to
  float focus;        // distance that depth of field keeps sharp
  float peak;         // log2 of the brightest hundredth
  uint bins[BINS];
};
