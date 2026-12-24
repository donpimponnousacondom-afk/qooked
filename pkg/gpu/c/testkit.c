/* For the tests only: writes a different number into every field of every struct that crosses the border. */
#include "qvk_abi.h"

void qvk_test_fill(Config *c, Info *i, Stats *s, ImageDesc *d, RasterDesc *r, PassDesc *p, Geom *q, Instance *t) {
    *c = (Config){ .hooks = 1, .width = 2, .height = 3, .vsync = 4, .hdr = 5, .validate = 6, .device = -7, .frames = 8, .careful = 9, .dry = 10 };
    *i = (Info){ .name = { 1 }, .driver = { 2 }, .vendor = 3, .device_type = 4, .driver_version = 5, .api_version = 6, .ray_query = 7, .position_fetch = 8, .swap_w = 9,
                 .swap_h = 10, .swap_hdr = 11, .hdr_offered = 12, .max_nits = 13, .memory_mb = 14, .validation = 15, .bc = 16, .subgroup = 17, .timestamps = 18, .devices = 19 };
    *s = (Stats){ .memory = 1, .buffers = 2, .images = 3, .pipes = 4, .blases = 5, .tlases = 6, .allocations = 7, .garbage = 8, .validation = 9, .errors = 10 };
    *d = (ImageDesc){ .w = 1, .h = 2, .d = 3, .mips = 4, .layers = 5, .format = 6, .usage = 7, .cube = 8, .array = 9 };
    *r = (RasterDesc){ .color_formats = { 1, 0, 0, 0, 0, 2 }, .colors = 3, .depth_format = 4, .topology = 5, .cull = 6, .front_cw = 7, .depth_test = 8, .depth_write = 9,
                       .depth_compare = 10, .blend = { 11, 0, 0, 0, 0, 12 }, .depth_bias = 13, .depth_bias_slope = 14, .wire = 15 };
    *p = (PassDesc){ .colors = { 1, 0, 0, 0, 0, 2 }, .ncolors = 3, .depth = 4, .clear = 5, .clear_depth = 6, .clear_color = { [0] = 7, [23] = 8 }, .x = 9, .y = 10, .w = 11, .h = 12 };
    *q = (Geom){ .vertex_addr = 1, .index_addr = 2, .stride = 3, .vertices = 4, .triangles = 5, .is_opaque = 6 };
    *t = (Instance){ .transform = { [0] = 1, [11] = 2 }, .custom_and_mask = 3, .sbt_and_flags = 4, .blas_addr = 5 };
}
