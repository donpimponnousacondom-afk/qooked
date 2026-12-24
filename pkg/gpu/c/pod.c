/* Copies arrays of any struct into a buffer, for packages that share structs with shaders. */
#include "qvk.h"
#include <stddef.h>
#include <stdint.h>

/* memory.c */
uint32_t qvk_buf_put_u8(uint32_t h, uint64_t at, const uint8_t *p, size_t n);
uint32_t qvk_buf_get_u8(uint32_t h, uint64_t at, uint8_t *p, size_t n);

uint32_t qvk_buf_put_pod(uint32_t buf, uint64_t at, const void *data, size_t count, uint32_t stride)
{
    return qvk_buf_put_u8(buf, at, (const uint8_t *)data, count * stride);
}

uint32_t qvk_buf_get_pod(uint32_t buf, uint64_t at, void *out, size_t count, uint32_t stride)
{
    return qvk_buf_get_u8(buf, at, (uint8_t *)out, count * stride);
}
