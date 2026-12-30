// Loops of the second listening page that numpy cannot do: each sample hangs on the one before.
// cc -O2 -shared -fPIC -o kerne.so kerne.c -lm
#include <math.h>
#include <stdlib.h>
static double at(const double *b, int n, double p) {
    int i = (int)floor(p);
    double f = p - i, y0 = b[(i - 1 + n) % n], y1 = b[(i + n) % n], y2 = b[(i + 1) % n], y3 = b[(i + 2) % n];
    double c1 = 0.5 * (y2 - y0), c2 = y0 - 2.5 * y1 + 2 * y2 - 0.5 * y3, c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    return ((c3 * f + c2) * f + c1) * f + y1;
}
// A two-pole filter without delay whose ringing bends: `mode` goes from low (0) over band (1) to high (2).
void svf(const double *in, const double *hz, const double *mode, double *out, int n, double rate, double damp, double drive) {
    double a = 0, b = 0;
    for (int i = 0; i < n; i++) {
        double g = tan(M_PI * fmin(fmax(hz[i], 10), 0.45 * rate) / rate), x = in[i] * drive;
        // The bent ringing makes it lose what is too much.
        double k = damp + 0.35 * (1 - (fabs(a) < 1e-6 ? 1 : tanh(a) / a)) * 4;
        double h = (x - (k + g) * a - b) / (1 + g * (g + k)), bp = g * h + a, lp = g * bp + b;
        a = g * h + bp; b = g * bp + lp;
        double m = mode[i], l = fmax(0, 1 - m), u = fmax(0, m - 1);
        out[i] = l * lp + (1 - l - u) * bp * (0.6 + 0.4 * damp) + u * h;
    }
}
// A delay with a filter and a bend in its loop: a comb, a string, a tape echo, a howl. `len` in samples.
void loop(const double *in, const double *len, double *out, int n, double back, double low, double high, double drive) {
    int m = 1 << 17;
    double *b = calloc(m, sizeof(double)), lp = 0, hp = 0;
    for (int i = 0; i < n; i++) {
        double y = at(b, m, i - fmax(len[i], 3) + m);
        lp += low * (y - lp); hp += high * (lp - hp);
        double v = in[i] + back * (lp - hp);
        b[i % m] = drive > 0 ? tanh(drive * v) / drive : v;
        out[i] = y;
    }
    free(b);
}
// `stages` all-passes at `hz`, with a bent way back.
void phaser(const double *in, const double *hz, double *out, int n, double rate, int stages, double back) {
    double z[32] = {0}, y = 0;
    for (int i = 0; i < n; i++) {
        double t = tan(M_PI * fmin(hz[i], 0.45 * rate) / rate), c = (t - 1) / (t + 1), x = in[i] + tanh(back * y);
        for (int k = 0; k < stages; k++) { double v = c * x + z[k]; z[k] = x - c * v; x = v; }
        y = x; out[i] = 0.5 * (in[i] + x);
    }
}
