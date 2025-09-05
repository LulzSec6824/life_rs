use std::time::Instant;

pub struct PerformanceMetrics {
    frame_time: f64,
    frame_count: u32,
    avg_frame_time: f64,
    frame_start: Instant,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            frame_time: 0.0,
            frame_count: 0,
            avg_frame_time: 0.0,
            frame_start: Instant::now(),
        }
    }
}

impl PerformanceMetrics {
    pub fn start_frame(&mut self) {
        self.frame_start = Instant::now();
    }

    pub fn end_frame(&mut self) {
        let end_time = Instant::now();
        let elapsed = end_time.duration_since(self.frame_start);
        self.frame_time = elapsed.as_secs_f64() * 1000.0; // in milliseconds

        self.frame_count += 1;
        // Update running average
        self.avg_frame_time = (self.avg_frame_time * (self.frame_count - 1) as f64
            + self.frame_time)
            / self.frame_count as f64;
    }

    pub fn get_frame_time(&self) -> f64 {
        self.frame_time
    }

    pub fn get_avg_frame_time(&self) -> f64 {
        self.avg_frame_time
    }

    pub fn get_performance_info(&self, fps: i32) -> String {
        format!(
            "FPS: {} \nFrame: {:.2} ms \nAvg: {:.2} ms",
            fps,
            self.get_frame_time(),
            self.get_avg_frame_time()
        )
    }
}
