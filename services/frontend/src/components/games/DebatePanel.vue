<template>
  <div class="debate-panel">
    <header class="panel-header">
      <div>
        <p class="panel-kicker">Sequential Debate Surface</p>
        <h3>林肯辩论</h3>
      </div>

      <div class="panel-badges">
        <span class="round-pill">{{ roundLabel }}</span>
        <span class="turn-pill">{{ currentSpeakerLabel }}</span>
      </div>
    </header>

    <div class="debate-grid">
      <section class="speech-column speech-column--pro">
        <div class="column-head">
          <span class="side-title">正方 Pro</span>
          <span class="side-chip" :class="{ active: currentTurn === 'pro' && !isFinished }">
            {{ proSpeeches.length }} 段
          </span>
        </div>

        <div class="speech-list">
          <article
            v-for="(speech, index) in proSpeeches"
            :key="`pro-${index}`"
            class="speech-bubble speech-bubble--pro"
          >
            {{ speech }}
          </article>

          <div v-if="!proSpeeches.length" class="empty-state">
            等待正方开始发言
          </div>
        </div>
      </section>

      <section class="composer">
        <div class="vs-chip">VS</div>

        <div class="composer-card">
          <p class="composer-label">当前发言位：{{ currentSpeakerLabel }}</p>
          <p class="composer-hint">
            {{ isFinished ? '辩论已结束，无法继续提交发言。' : '输入本回合内容并提交，系统会按顺序推进轮次。' }}
          </p>

          <textarea
            v-model="draft"
            :disabled="isFinished"
            :placeholder="composerPlaceholder"
            rows="7"
          ></textarea>

          <div class="composer-actions">
            <button
              class="primary-btn"
              :disabled="isFinished || !draft.trim()"
              @click="submitSpeech"
            >
              提交发言
            </button>
            <button class="secondary-btn" :disabled="isFinished" @click="endDebate">
              结束辩论
            </button>
          </div>
        </div>

        <div class="micro-stats">
          <article>
            <span class="micro-label">正方</span>
            <strong>{{ proSpeeches.length }}</strong>
          </article>
          <article>
            <span class="micro-label">反方</span>
            <strong>{{ conSpeeches.length }}</strong>
          </article>
          <article>
            <span class="micro-label">记录</span>
            <strong>{{ transcript.length }}</strong>
          </article>
        </div>
      </section>

      <section class="speech-column speech-column--con">
        <div class="column-head">
          <span class="side-title">反方 Con</span>
          <span class="side-chip" :class="{ active: currentTurn === 'con' && !isFinished }">
            {{ conSpeeches.length }} 段
          </span>
        </div>

        <div class="speech-list">
          <article
            v-for="(speech, index) in conSpeeches"
            :key="`con-${index}`"
            class="speech-bubble speech-bubble--con"
          >
            {{ speech }}
          </article>

          <div v-if="!conSpeeches.length" class="empty-state">
            等待反方接力发言
          </div>
        </div>
      </section>
    </div>

    <section class="transcript">
      <div class="transcript-head">
        <span>发言记录</span>
        <span class="transcript-subtitle">{{ isFinished ? '已归档' : '实时滚动' }}</span>
      </div>

      <div class="transcript-list">
        <article
          v-for="(entry, index) in transcript"
          :key="`${entry.round}-${entry.side}-${index}`"
          class="transcript-item"
        >
          <div class="transcript-index">R{{ entry.round }}</div>

          <div class="transcript-content">
            <div class="transcript-meta">
              <span class="transcript-side">{{ labelForSide(entry.side) }}</span>
              <span class="transcript-note">已记录</span>
            </div>
            <p>{{ entry.content }}</p>
          </div>
        </article>

        <div v-if="!transcript.length" class="empty-transcript">
          这里会显示所有轮次的发言记录。
        </div>
      </div>
    </section>
  </div>
</template>

<script setup>
import { computed, ref } from 'vue'

const props = defineProps({
  gameState: {
    type: Object,
    default: () => ({
      round: 1,
      currentTurn: 'pro',
      finished: false,
      speeches: {
        pro: [],
        con: [],
      },
      transcript: [],
    }),
  },
})

const emit = defineEmits(['action'])

const draft = ref('')

const state = computed(() => {
  const source = props.gameState ?? {}

  return {
    round: source.round ?? 1,
    currentTurn: source.currentTurn ?? 'pro',
    finished: Boolean(source.finished),
    speeches: {
      pro: Array.isArray(source.speeches?.pro) ? source.speeches.pro : [],
      con: Array.isArray(source.speeches?.con) ? source.speeches.con : [],
    },
    transcript: Array.isArray(source.transcript) ? source.transcript : [],
  }
})

const isFinished = computed(() => state.value.finished)
const currentTurn = computed(() => (isFinished.value ? null : state.value.currentTurn))
const roundLabel = computed(() => (isFinished.value ? '辩论结束' : `第 ${state.value.round} 轮`))
const currentSpeakerLabel = computed(() => {
  if (isFinished.value) {
    return '辩论已结束'
  }

  return currentTurn.value === 'con' ? '反方发言' : '正方发言'
})

const composerPlaceholder = computed(() => {
  if (isFinished.value) {
    return '辩论已结束'
  }

  return `请输入${currentSpeakerLabel.value}内容…`
})

const proSpeeches = computed(() => state.value.speeches.pro)
const conSpeeches = computed(() => state.value.speeches.con)
const transcript = computed(() => state.value.transcript)

function submitSpeech() {
  const content = draft.value.trim()
  if (!content || isFinished.value) return

  emit('action', {
    type: 'speech',
    side: currentTurn.value || 'pro',
    content,
  })

  draft.value = ''
}

function endDebate() {
  if (isFinished.value) return
  emit('action', { type: 'end_debate' })
}

function labelForSide(side) {
  if (side === 'pro') return '正方'
  if (side === 'con') return '反方'
  return '裁判'
}
</script>

<style scoped>
.debate-panel {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 1.15rem;
  padding: 1.1rem;
  border-radius: var(--radius-xl);
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.03), rgba(255, 255, 255, 0.015));
  border: 1px solid rgba(155, 174, 201, 0.12);
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 1rem;
}

.panel-kicker {
  margin: 0 0 0.35rem;
  color: var(--accent-cyan);
  font-size: 0.75rem;
  letter-spacing: 0.14em;
  text-transform: uppercase;
}

.panel-header h3 {
  margin: 0;
  font-size: 1.35rem;
  letter-spacing: -0.02em;
}

.panel-badges {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 0.5rem;
}

.round-pill,
.turn-pill,
.side-chip {
  padding: 0.45rem 0.7rem;
  border-radius: 999px;
  font-size: 0.8rem;
  white-space: nowrap;
}

.round-pill {
  background: rgba(110, 168, 255, 0.08);
  border: 1px solid rgba(110, 168, 255, 0.2);
  color: var(--text-primary);
}

.turn-pill {
  background: rgba(93, 228, 207, 0.08);
  border: 1px solid rgba(93, 228, 207, 0.2);
  color: var(--text-secondary);
}

.debate-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 320px minmax(0, 1fr);
  gap: 0.9rem;
  min-width: 0;
}

.speech-column {
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
  min-width: 0;
  padding: 1rem;
  border-radius: var(--radius-xl);
  background: rgba(8, 14, 25, 0.58);
  border: 1px solid rgba(155, 174, 201, 0.1);
}

.speech-column--pro {
  box-shadow: inset 0 0 0 1px rgba(110, 168, 255, 0.05);
}

.speech-column--con {
  box-shadow: inset 0 0 0 1px rgba(255, 184, 107, 0.05);
}

.column-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.side-title {
  font-size: 0.95rem;
  font-weight: 700;
}

.side-chip {
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(155, 174, 201, 0.12);
  color: var(--text-secondary);
}

.side-chip.active {
  border-color: rgba(93, 228, 207, 0.34);
  color: var(--text-primary);
  background: rgba(93, 228, 207, 0.08);
}

.speech-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  min-height: 18rem;
}

.speech-bubble {
  padding: 0.85rem 0.95rem;
  border-radius: 16px;
  line-height: 1.7;
  font-size: 0.88rem;
  word-break: break-word;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(155, 174, 201, 0.08);
}

.speech-bubble--pro {
  border-left: 3px solid var(--accent-blue);
}

.speech-bubble--con {
  border-right: 3px solid var(--accent-orange);
  text-align: right;
}

.empty-state {
  display: grid;
  place-items: center;
  flex: 1;
  min-height: 8rem;
  color: var(--text-muted);
  border-radius: 16px;
  border: 1px dashed rgba(155, 174, 201, 0.14);
  background: rgba(255, 255, 255, 0.015);
}

.composer {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.9rem;
  min-width: 0;
}

.vs-chip {
  width: 3rem;
  height: 3rem;
  border-radius: 999px;
  display: grid;
  place-items: center;
  color: var(--text-muted);
  font-weight: 800;
  letter-spacing: 0.08em;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(155, 174, 201, 0.12);
}

.composer-card {
  width: 100%;
  padding: 1rem;
  border-radius: var(--radius-xl);
  background: rgba(16, 25, 40, 0.9);
  border: 1px solid rgba(155, 174, 201, 0.12);
  box-shadow: var(--shadow-md);
}

.composer-label {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 700;
}

.composer-hint {
  margin: 0.35rem 0 0;
  color: var(--text-secondary);
  font-size: 0.84rem;
  line-height: 1.6;
}

.composer-card textarea {
  width: 100%;
  margin-top: 0.9rem;
  padding: 0.9rem;
  border-radius: 14px;
  border: 1px solid rgba(155, 174, 201, 0.14);
  background: rgba(7, 12, 22, 0.9);
  color: var(--text-primary);
  resize: none;
  line-height: 1.7;
  outline: none;
  transition: border-color 0.18s ease, box-shadow 0.18s ease;
}

.composer-card textarea:focus {
  border-color: rgba(110, 168, 255, 0.42);
  box-shadow: 0 0 0 3px rgba(110, 168, 255, 0.1);
}

.composer-card textarea:disabled {
  opacity: 0.7;
  cursor: not-allowed;
}

.composer-actions {
  display: flex;
  gap: 0.65rem;
  margin-top: 0.9rem;
}

.primary-btn,
.secondary-btn {
  flex: 1;
  border-radius: 999px;
  padding: 0.75rem 1rem;
  border: 1px solid transparent;
  cursor: pointer;
  transition:
    transform 0.18s ease,
    opacity 0.18s ease,
    border-color 0.18s ease,
    background 0.18s ease;
}

.primary-btn {
  background: linear-gradient(135deg, rgba(110, 168, 255, 0.92), rgba(93, 228, 207, 0.82));
  color: #08111f;
  font-weight: 700;
}

.secondary-btn {
  background: rgba(255, 255, 255, 0.04);
  color: var(--text-primary);
  border-color: rgba(155, 174, 201, 0.16);
}

.primary-btn:hover:not(:disabled),
.secondary-btn:hover:not(:disabled) {
  transform: translateY(-1px);
}

.primary-btn:disabled,
.secondary-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.micro-stats {
  width: 100%;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.7rem;
}

.micro-stats article {
  padding: 0.8rem 0.75rem;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(155, 174, 201, 0.1);
  text-align: center;
}

.micro-label {
  display: block;
  color: var(--text-muted);
  font-size: 0.72rem;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.micro-stats strong {
  display: block;
  margin-top: 0.35rem;
  font-size: 1rem;
}

.transcript {
  padding: 1rem;
  border-radius: var(--radius-xl);
  background: rgba(8, 14, 25, 0.58);
  border: 1px solid rgba(155, 174, 201, 0.1);
}

.transcript-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  margin-bottom: 0.9rem;
  font-weight: 700;
}

.transcript-subtitle {
  color: var(--text-secondary);
  font-size: 0.82rem;
  font-weight: 500;
}

.transcript-list {
  display: grid;
  gap: 0.75rem;
}

.transcript-item {
  display: flex;
  gap: 0.85rem;
  padding: 0.85rem;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(155, 174, 201, 0.08);
}

.transcript-index {
  flex: 0 0 auto;
  width: 3rem;
  height: 3rem;
  border-radius: 14px;
  display: grid;
  place-items: center;
  background: rgba(110, 168, 255, 0.08);
  border: 1px solid rgba(110, 168, 255, 0.18);
  font-weight: 800;
  color: var(--text-primary);
}

.transcript-content {
  min-width: 0;
  flex: 1;
}

.transcript-meta {
  display: flex;
  justify-content: space-between;
  gap: 0.75rem;
  align-items: center;
}

.transcript-side {
  font-size: 0.82rem;
  font-weight: 700;
}

.transcript-note {
  color: var(--text-muted);
  font-size: 0.74rem;
}

.transcript-content p {
  margin: 0.45rem 0 0;
  color: var(--text-secondary);
  line-height: 1.7;
  word-break: break-word;
}

.empty-transcript {
  min-height: 6rem;
  display: grid;
  place-items: center;
  color: var(--text-muted);
  border-radius: 16px;
  border: 1px dashed rgba(155, 174, 201, 0.14);
  background: rgba(255, 255, 255, 0.015);
}

@media (max-width: 1180px) {
  .debate-grid {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 720px) {
  .panel-header,
  .transcript-head {
    flex-direction: column;
    align-items: stretch;
  }

  .panel-badges {
    align-items: flex-start;
  }

  .composer-actions {
    flex-direction: column;
  }
}
</style>
