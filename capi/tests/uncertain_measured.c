/* Given the measured _u and _f32_u calls, when four C99 threads call both forms repeatedly, then
 * each thread gets its own values, notes and errors. Exit code 0 is success. */
#include "ricemath_helmholtz_uncertain.h"
#include <pthread.h>
#include <string.h>

static int failed[4];
static int ids[4] = {0, 1, 2, 3};

static void * work(void * arg)
{
    int id = *(int *)arg;
    int i;
    for (i = 0; i < 2000; i++) {
        rm_measured_out o = {-1.0, -2.0, -3};
        rm_measured_out_f32 of = {-1.0f, -2.0f, -3};
        rm_measured t = {250.0 + id, 0.1};
        rm_measured_f32 tf = {250.0f + (float)id, 0.1f};
        int32_t c = rm_helmholtz_sublimation_pressure_u(t, &o, NULL);
        int32_t cf = rm_helmholtz_sublimation_pressure_f32_u(tf, &of, NULL);
        rm_measured edge = {50.5, 1.0};
        rm_measured_out w = {-1.0, -2.0, -3};
        rm_measured bad = {250.0, -1.0};
        rm_measured_out e = {-1.0, -2.0, -3};
        if (c != 0 || cf != 0 || o.note != 0 || !(o.std_dev > 0.0) || !(of.std_dev > 0.0f)) {
            failed[id] = 1;
        }
        if (rm_helmholtz_sublimation_pressure_u(edge, &w, NULL) != 0 || w.note != RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256) {
            failed[id] = 2;
        }
        if (strlen(rm_helmholtz_note_text(w.note)) == 0) {
            failed[id] = 3;
        }
        if (rm_helmholtz_sublimation_pressure_u(bad, &e, NULL) != RM_HELMHOLTZ_BAD_STD_DEV + 256 || e.note != -3) {
            failed[id] = 4;
        }
    }
    return NULL;
}

int main(void)
{
    pthread_t th[4];
    int i;
    for (i = 0; i < 4; i++) {
        pthread_create(&th[i], NULL, work, &ids[i]);
    }
    for (i = 0; i < 4; i++) {
        pthread_join(th[i], NULL);
    }
    for (i = 0; i < 4; i++) {
        if (failed[i]) {
            return 10 + failed[i];
        }
    }
    return 0;
}
