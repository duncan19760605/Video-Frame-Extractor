use std::collections::HashMap;
use std::sync::Mutex;
use tokio::sync::watch;

/// 管理執行中 FFmpeg 工作的取消通道（規格 §13.3／NFR-001）
pub struct JobManager {
    senders: Mutex<HashMap<String, watch::Sender<bool>>>,
}

impl JobManager {
    pub fn new() -> Self {
        Self { senders: Mutex::new(HashMap::new()) }
    }
    pub fn has(&self, id: &str) -> bool {
        self.senders.lock().unwrap().contains_key(id)
    }
    pub fn insert(&self, id: String, tx: watch::Sender<bool>) {
        self.senders.lock().unwrap().insert(id, tx);
    }
    pub fn remove(&self, id: &str) -> Option<watch::Sender<bool>> {
        self.senders.lock().unwrap().remove(id)
    }
    pub fn running_count(&self) -> usize {
        self.senders.lock().unwrap().len()
    }
    /// 廣播取消給所有執行中的工作並清空管理器，回傳實際通知的工作數。
    /// 用於程式離開時收尾（避免 ffmpeg 變成孤兒行程）。
    /// 注意：release profile 為 panic = "abort"，此處不使用 unwrap 以免鎖中毒時連鎖 abort。
    pub fn cancel_all(&self) -> usize {
        let Ok(mut map) = self.senders.lock() else { return 0 };
        let n = map.len();
        for (_, tx) in map.drain() {
            let _ = tx.send(true);
        }
        n
    }
}

impl Default for JobManager {
    fn default() -> Self { Self::new() }
}