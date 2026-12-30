/* The structs of ../src/gpu.blood, field by field. The test "struct sizes" compares the two. */
#ifndef QVK_ABI_H
#define QVK_ABI_H
#include <stdint.h>

typedef struct { uint64_t hooks; uint32_t width, height, vsync, hdr, validate; int32_t device; uint32_t frames, careful, dry, trail; } Config;
typedef struct {
    uint8_t name[256], driver[256];
    uint32_t vendor, device_type, driver_version, api_version, ray_query, position_fetch, swap_w, swap_h, swap_hdr, hdr_offered;
    float max_nits;
    uint32_t memory_mb, validation, bc, subgroup, timestamps, devices;
} Info;
typedef struct {
    uint64_t memory, peak;
    uint32_t buffers, images, pipes, blases, tlases, allocations, garbage, validation, errors, made;
} Stats;
typedef struct { uint8_t said[128]; uint32_t sent, done, told, timed, finished, begun; } Loss;
typedef struct { uint32_t w, h, d, mips, layers, format, usage, cube, array; } ImageDesc;
typedef struct {
    uint32_t color_formats[6], colors, depth_format, topology, cull, front_cw, depth_test, depth_write, depth_compare, blend[6];
    float depth_bias, depth_bias_slope;
    uint32_t wire;
} RasterDesc;
typedef struct {
    uint32_t colors[6], ncolors, depth, clear;
    float clear_depth, clear_color[24];
    uint32_t x, y, w, h;
} PassDesc;
typedef struct { uint64_t vertex_addr, index_addr; uint32_t stride, vertices, triangles, is_opaque; } Geom;
typedef struct { float transform[12]; uint32_t custom_and_mask, sbt_and_flags; uint64_t blas_addr; } Instance;

enum { KIND_GPU, KIND_UPLOAD, KIND_READBACK, KIND_NEAR /* the CPU writes straight into the card's memory */ };
enum {
    FMT_NONE, FMT_R8, FMT_RG8, FMT_RGBA8, FMT_RGBA8_SRGB, FMT_BGRA8, FMT_R16F, FMT_RG16F, FMT_RGBA16F, FMT_R32F, FMT_RG32F,
    FMT_RGBA32F, FMT_R32U, FMT_RG32U, FMT_RGB10A2, FMT_RG11B10F, FMT_R16U, FMT_D32F, FMT_BC1, FMT_BC1_SRGB, FMT_BC3,
    FMT_BC3_SRGB, FMT_BC4, FMT_BC5, FMT_BC6H, FMT_BC7, FMT_BC7_SRGB, FMT_COUNT
};
enum { USE_SAMPLED = 1, USE_STORAGE = 2, USE_TARGET = 4 };
enum { BLAS_FAST_BUILD = 1, BLAS_UPDATABLE = 2, BLAS_COMPACT = 4, BLAS_POSITIONS = 8 };
enum { CLEAR_DEPTH = 256 };
enum { FRAME_OK, FRAME_RESIZE, FRAME_LOST, FRAME_HIDDEN };
#endif
