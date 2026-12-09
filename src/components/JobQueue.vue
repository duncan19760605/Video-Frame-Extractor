<script setup lang="ts">
import { useJobStore } from "@/stores/jobStore";

const jobs = useJobStore();

const statusLabel: Record<string, string> = {
  pending: "等待中",
  analyzing: "分析中",
  running: "處理中",
  completed: "已完成",
  cancelled: "已取消",
  failed: "失敗",
};
</script>

<template>
  <section class="card queue">
    <div class="head">
      <h3 class="section-title" style="margin:0">處理佇列</h3>
      <div class="actions">
        <button class="btn-secondary" :disabled="!jobs.queue.length" @click="jobs.clearCompleted()">清除已完成</button>
      </div>
    </div>

    <div v-if="!jobs.queue.length" class="empty">尚無影片。請選擇或拖曳影片檔案。</div>
    <div v-else class="list">
      <div v-for="(item, i) in jobs.queue" :key="item.job.id" class="qitem" :class="item.job.status">
        <div class="main">
          <span class="name" :title="item.job.video_filename">{{ item.job.video_filename }}</span>
          <span class="meta">
            {{ item.video ? `${item.video.width}×${item.video.height}` : "-" }}
            · {{ statusLabel[item.job.status] }}
          </span>
        </div>
        <div class="barwrap">
          <div class="progress"><div class="bar" :style="{ width: Math.round(item.job.progress_percent) + '%' }" /></div>
          <span class="pct">{{ Math.round(item.job.progress_percent) }}%</span>
        </div>
        <div class="btns">
          <button
            v-if="item.job.status === 'pending' && i > 0"
            class="icon-btn" title="上移" @click="jobs.moveUp(i)">↑</button>
          <button
            v-if="item.job.status === 'pending' && i < jobs.queue.length - 1"
            class="icon-btn" title="下移" @click="jobs.moveDown(i)">↓</button>
          <button v-if="item.job.status === 'failed'" class="icon-btn" title="重試" @click="jobs.retryAt(i)">↻</button>
          <button
            v-if="item.job.status === 'pending'"
            class="icon-btn danger" title="移除" @click="jobs.removeAt(i)">✕</button>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.queue { max-height: 360px; display: flex; flex-direction: column; }
.head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; }
.actions { display: flex; gap: 8px; }
.empty { color: var(--c-text-secondary); padding: 24px; text-align: center; }
.list { overflow-y: auto; display: flex; flex-direction: column; gap: 8px; }
.qitem {
  display: grid;
  grid-template-columns: 1fr 140px auto;
  gap: 12px;
  align-items: center;
  padding: 10px 12px;
  background: #030b12;
  border: 1px solid var(--c-border);
  border-radius: 9px;
}
.qitem.running { border-color: var(--c-cyan); }
.qitem.failed { border-color: var(--c-danger); }
.qitem.completed { border-color: var(--c-success); }
.main { display: flex; flex-direction: column; min-width: 0; }
.name { color: var(--c-text-primary); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.meta { color: var(--c-text-secondary); font-size: 12px; }
.barwrap { display: flex; align-items: center; gap: 8px; }
.barwrap .progress { flex: 1; }
.pct { color: var(--c-text-secondary); font-size: 12px; min-width: 36px; text-align: right; }
.btns { display: flex; gap: 4px; }
.icon-btn {
  width: 28px; height: 28px;
  background: transparent;
  border: 1px solid var(--c-border);
  border-radius: 6px;
  color: var(--c-cyan-soft);
  cursor: pointer;
}
.icon-btn:hover { border-color: var(--c-cyan); }
.icon-btn.danger { color: var(--c-danger); border-color: var(--c-danger); }
</style>