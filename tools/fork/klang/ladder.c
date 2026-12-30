// The new filter of the listening page: a ladder whose every stage saturates, after the well-known one-step solution of the
// zero-delay loop. `fat` gives back the bottom that resonance takes. cc -O2 -shared -fPIC -o ladder.so ladder.c -lm
#include <math.h>
static double T(double x) { double a = x * x; return a < 1e-8 ? 1.0 : tanh(x) / x; }
void ladder(const double *in, const double *hz, double *out, int n, double rate, double reso, double drive, double fat, double soft) {
    double s0 = 0, s1 = 0, s2 = 0, s3 = 0, zi = 0, r = 4.0 * reso;
    for (int i = 0; i < n; i++) {
        double f = tan(M_PI * fmin(hz[i], 0.45 * rate) / rate), x = in[i] * drive * (1 + fat * r);
        double ih = 0.5 * (x + zi), k = soft;
        zi = x;
        double t0 = T(k * (ih - r * s3)), t1 = T(k * s0), t2 = T(k * s1), t3 = T(k * s2), t4 = T(k * s3);
        double g0 = 1 / (1 + f * t1), g1 = 1 / (1 + f * t2), g2 = 1 / (1 + f * t3), g3 = 1 / (1 + f * t4);
        double f3 = f * t3 * g3, f2 = f * t2 * g2 * f3, f1 = f * t1 * g1 * f2, f0 = f * t0 * g0 * f1;
        double y3 = (g3 * s3 + f3 * g2 * s2 + f2 * g1 * s1 + f1 * g0 * s0 + f0 * x) / (1 + r * f0);
        double xx = t0 * (x - r * y3), y0 = t1 * g0 * (s0 + f * xx), y1 = t2 * g1 * (s1 + f * y0), y2 = t3 * g2 * (s2 + f * y1);
        s0 += 2 * f * (xx - y0); s1 += 2 * f * (y0 - y1); s2 += 2 * f * (y1 - y2); s3 += 2 * f * (y2 - t4 * y3);
        out[i] = y3;
    }
}
