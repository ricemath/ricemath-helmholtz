/* The second header first, then the optional header: it must compile and keep the layouts. */
#include "other_measured.h"
#include "ricemath_helmholtz_uncertain.h"
#include <stddef.h>

typedef char size_out[sizeof(rm_measured_out) == 24 ? 1 : -1];
typedef char size_out_f32[sizeof(rm_measured_out_f32) == 12 ? 1 : -1];

int main(void)
{
    rm_measured_out_f32 out = {0.0F, 0.0F, 0};
    return out.note;
}
