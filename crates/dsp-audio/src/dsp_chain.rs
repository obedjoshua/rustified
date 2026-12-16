use std::f32::consts::PI;

/// Single-channel Direct Form I RBJ Biquad Filter (allocation-free)
#[derive(Debug, Clone, Copy, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    pub fn peaking(sample_rate: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * PI * freq.clamp(20.0, sample_rate * 0.45) / sample_rate;
        let alpha = omega.sin() / (2.0 * q.max(0.1));
        let cos_w = omega.cos();

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            ..Default::default()
        }
    }

    #[inline(always)]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// 10-Band Stereo Parametric EQ + Automatic Headroom Preamp + Brickwall Limiter
pub struct MasterDspProcessor {
    sample_rate: f32,
    bands_l: [Biquad; 10],
    bands_r: [Biquad; 10],
    headroom_linear: f32,
    limiter_env: f32,
}

impl MasterDspProcessor {
    pub const FREQUENCIES: [f32; 10] = [
        31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
    ];

    pub fn new(sample_rate: f32) -> Self {
        let mut proc = Self {
            sample_rate,
            bands_l: [Biquad::default(); 10],
            bands_r: [Biquad::default(); 10],
            headroom_linear: 1.0,
            limiter_env: 0.0,
        };
        proc.set_gains(&[0.0; 10]);
        proc
    }

    /// Headroom Preamp (dB) = -max(0, max_i(Gain_i))
    pub fn set_gains(&mut self, gains_db: &[f32; 10]) {
        let max_boost = gains_db.iter().copied().fold(0.0_f32, f32::max);
        self.headroom_linear = 10.0_f32.powf(-max_boost / 20.0);

        for (i, &gain) in gains_db.iter().enumerate() {
            let bq = Biquad::peaking(self.sample_rate, Self::FREQUENCIES[i], 1.41, gain);
            self.bands_l[i] = bq;
            self.bands_r[i] = bq;
        }
    }

    /// Strictly zero-allocation per-frame stereo processing
    #[inline(always)]
    pub fn process_stereo_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let mut l = left * self.headroom_linear;
        let mut r = right * self.headroom_linear;

        for i in 0..10 {
            l = self.bands_l[i].process(l);
            r = self.bands_r[i].process(r);
        }

        // Fast-attack, 50ms-release brickwall peak limiter (-0.3 dBFS ceiling)
        let peak = l.abs().max(r.abs());
        let release_coeff = (-1.0 / (0.050 * self.sample_rate)).exp();
        if peak > self.limiter_env {
            self.limiter_env = peak;
        } else {
            self.limiter_env = release_coeff * self.limiter_env + (1.0 - release_coeff) * peak;
        }

        let ceiling = 0.966; // -0.3 dBFS
        let gain = if self.limiter_env > ceiling {
            ceiling / self.limiter_env
        } else {
            1.0
        };

        ((l * gain).clamp(-1.0, 1.0), (r * gain).clamp(-1.0, 1.0))
    }
}
