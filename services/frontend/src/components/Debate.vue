<template>
  <div class="debate-wrapper">
    <!-- Topic -->
    <div class="card debate-topic" v-if="state">
      <p class="topic-label">辩题</p>
      <h2 class="topic-text">{{ state.topic }}</h2>
      <div class="round-info">
        第 {{ state.round }} / {{ state.max_rounds }} 轮
      </div>
    </div>

    <!-- History -->
    <div class="card debate-history" ref="historyEl">
      <p v-if="!state || state.history.length === 0" class="muted">暂无发言记录</p>
      <div
        v-for="(entry, i) in state?.history ?? []"
        :key="i"
        :class="['debate-entry', entry.actor_id === actorId ? 'entry-mine' : 'entry-theirs']"
      >
        <div class="entry-header">
          <span class="entry-actor">{{ entry.actor_id }}</span>
          <span class="entry-round">第 {{ i + 1 }} 轮</span>
        </div>
        <p class="entry-content">{{ entry.content }}</p>
      </div>
    </div>

    <!-- Input -->
    <div class="card debate-input-area">
      <div class="turn-status">
        <span v-if="isMyTurn" class="status-turn">轮到你发言</span>
        <span v-else class="status-wait">
          等待对手：{{ state?.current_actor_id }}
        </span>
      </div>
      <form class="input-row" @submit.prevent="handleSubmit">
        <textarea
          v-model="inputText"
          class="debate-textarea"
          placeholder="输入你的发言..."
          :disabled="!isMyTurn || !connected"
          rows="3"
          maxlength="2000"
          @keydown.ctrl.enter="handleSubmit"
          :aria-label="'发言输入框'"
        />
        <button
          type="submit"
          class="btn-primary submit-btn"
          :disabled="!isMyTurn || !connected || inputText.trim() === ''"
        >
          发言
        </button>
      </form>
      <p class="input-hint">Ctrl + Enter 快速发送</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick } from 'vue'
import type { DebateState, DebateAction } from '@/types'

const props = defineProps<{
  state: DebateState | null
  actorId: string
  connected: boolean
}>()

const emit = defineEmits<{
  (e: 'action', action: DebateAction): void
}>()

const inputText = ref('')
const historyEl = ref<HTMLElement | null>(null)

const isMyTurn = computed(
  () => props.state?.current_actor_id === props.actorId && props.connected
)

// Auto-scroll history to bottom when new entries arrive
watch(
  () => props.state?.history.length,
  async () => {
    await nextTick()
    if (historyEl.value) {
      historyEl.value.scrollTop = historyEl.value.scrollHeight
    }
  }
)

function handleSubmit() {
  const content = inputText.value.trim()
  if (!content || !isMyTurn.value) return
  emit('action', { actor_id: props.actorId, content })
  inputText.value = ''
}
</script>

<style scoped>
.debate-wrapper {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.debate-topic {
  text-align: center;
}

.topic-label {
  font-size: 0.8rem;
  color: var(--color-text-muted);
  text-transform: uppercase;
  letter-spacing: 0.08em;
  margin-bottom: 0.4rem;
}

.topic-text {
  font-size: 1.3rem;
  font-weight: 700;
  margin-bottom: 0.5rem;
}

.round-info {
  font-size: 0.85rem;
  color: var(--color-text-muted);
}

.debate-history {
  min-height: 240px;
  max-height: 420px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.debate-entry {
  padding: 0.75rem 1rem;
  border-radius: var(--radius);
  max-width: 80%;
}

.entry-mine {
  background: rgba(108, 99, 255, 0.12);
  border: 1px solid rgba(108, 99, 255, 0.25);
  align-self: flex-end;
}

.entry-theirs {
  background: var(--color-bg);
  border: 1px solid var(--color-border);
  align-self: flex-start;
}

.entry-header {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  margin-bottom: 0.35rem;
}

.entry-actor {
  font-size: 0.8rem;
  font-weight: 700;
  color: var(--color-primary);
}

.entry-round {
  font-size: 0.75rem;
  color: var(--color-text-muted);
}

.entry-content {
  font-size: 0.95rem;
  line-height: 1.6;
  white-space: pre-wrap;
  word-break: break-word;
}

.debate-input-area {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.turn-status {
  font-size: 0.95rem;
  font-weight: 600;
}

.status-turn {
  color: var(--color-success);
}

.status-wait {
  color: var(--color-text-muted);
}

.input-row {
  display: flex;
  gap: 0.75rem;
  align-items: flex-end;
}

.debate-textarea {
  flex: 1;
  resize: vertical;
  min-height: 72px;
  font-size: 0.95rem;
  line-height: 1.5;
  background: var(--color-bg);
  color: var(--color-text);
  border: 1px solid var(--color-border);
  border-radius: var(--radius);
  padding: 0.6rem 0.75rem;
  outline: none;
  transition: border-color 0.2s;
}

.debate-textarea:focus {
  border-color: var(--color-primary);
}

.submit-btn {
  white-space: nowrap;
  align-self: flex-end;
  padding: 0.6rem 1.5rem;
}

.input-hint {
  font-size: 0.78rem;
  color: var(--color-text-muted);
}

.muted {
  color: var(--color-text-muted);
  font-size: 0.95rem;
}
</style>
