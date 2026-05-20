<template>
  <div class="debate-panel">
    <div class="panel-header">
      <h2>林肯辩论</h2>
      <span class="round-info">第 {{ currentRound }} 轮</span>
    </div>

    <div class="debate-arena">
      <div class="side side-pro">
        <div class="side-header">
          <span class="side-label">正方</span>
          <span class="side-role">Pro</span>
        </div>
        <div class="speeches-list">
          <div 
            v-for="(speech, index) in proSpeeches" 
            :key="index"
            class="speech-bubble"
          >
            {{ speech }}
          </div>
        </div>
        <div v-if="isProTurn" class="input-area">
          <textarea 
            v-model="proInput" 
            placeholder="输入你的发言..."
            rows="3"
          ></textarea>
          <button class="submit-btn" @click="submitSpeech('pro')">提交</button>
        </div>
      </div>

      <div class="center-stage">
        <div class="vs-badge">VS</div>
        <div class="judge-area">
          <span class="judge-label">裁判</span>
          <button class="judge-btn" @click="endDebate">结束辩论</button>
        </div>
      </div>

      <div class="side side-con">
        <div class="side-header">
          <span class="side-label">反方</span>
          <span class="side-role">Con</span>
        </div>
        <div class="speeches-list">
          <div 
            v-for="(speech, index) in conSpeeches" 
            :key="index"
            class="speech-bubble"
          >
            {{ speech }}
          </div>
        </div>
        <div v-if="isConTurn" class="input-area">
          <textarea 
            v-model="conInput" 
            placeholder="输入你的发言..."
            rows="3"
          ></textarea>
          <button class="submit-btn" @click="submitSpeech('con')">提交</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'

const props = defineProps({
  gameState: {
    type: Object,
    default: () => ({}),
  },
})

const emit = defineEmits(['action'])

const currentRound = ref(1)
const proSpeeches = ref([])
const conSpeeches = ref([])
const proInput = ref('')
const conInput = ref('')
const currentTurn = ref('pro')

const isProTurn = computed(() => currentTurn.value === 'pro')
const isConTurn = computed(() => currentTurn.value === 'con')

function submitSpeech(side) {
  const input = side === 'pro' ? proInput.value : conInput.value
  if (!input.trim()) return

  if (side === 'pro') {
    proSpeeches.value.push(input)
    proInput.value = ''
    currentTurn.value = 'con'
  } else {
    conSpeeches.value.push(input)
    conInput.value = ''
    currentTurn.value = 'pro'
    currentRound.value++
  }

  emit('action', { type: 'speech', side, content: input })
}

function endDebate() {
  emit('action', { type: 'end_debate' })
}
</script>

<style scoped>
.debate-panel {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
  padding: 2rem;
  background: var(--bg-secondary);
  border-radius: 20px;
  border: 1px solid var(--border-color);
  box-shadow: var(--shadow-lg);
  width: 100%;
  max-width: 900px;
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.panel-header h2 {
  font-size: 1.5rem;
  font-weight: 600;
}

.round-info {
  font-size: 0.875rem;
  color: var(--text-secondary);
  padding: 0.375rem 0.75rem;
  background: var(--bg-tertiary);
  border-radius: 6px;
}

.debate-arena {
  display: flex;
  gap: 1rem;
  align-items: stretch;
}

.side {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-height: 300px;
}

.side-pro {
  background: linear-gradient(135deg, rgba(74, 158, 255, 0.1), transparent);
  padding: 1rem;
  border-radius: 12px;
  border: 1px solid rgba(74, 158, 255, 0.2);
}

.side-con {
  background: linear-gradient(135deg, rgba(255, 159, 67, 0.1), transparent);
  padding: 1rem;
  border-radius: 12px;
  border: 1px solid rgba(255, 159, 67, 0.2);
}

.side-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.side-label {
  font-weight: 600;
}

.side-pro .side-label {
  color: var(--accent-blue);
}

.side-con .side-label {
  color: var(--accent-orange);
}

.side-role {
  font-size: 0.75rem;
  padding: 0.25rem 0.5rem;
  background: var(--bg-tertiary);
  border-radius: 4px;
  color: var(--text-secondary);
}

.speeches-list {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  overflow-y: auto;
}

.speech-bubble {
  padding: 0.75rem 1rem;
  background: var(--bg-tertiary);
  border-radius: 12px;
  font-size: 0.875rem;
  line-height: 1.5;
}

.side-pro .speech-bubble {
  border-left: 3px solid var(--accent-blue);
}

.side-con .speech-bubble {
  border-right: 3px solid var(--accent-orange);
  text-align: right;
}

.input-area {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.input-area textarea {
  width: 100%;
  padding: 0.75rem;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-primary);
  color: var(--text-primary);
  font-family: inherit;
  font-size: 0.875rem;
  resize: none;
}

.input-area textarea:focus {
  outline: none;
  border-color: var(--accent-blue);
}

.submit-btn {
  padding: 0.625rem 1rem;
  border: none;
  background: var(--accent-blue);
  color: white;
  font-size: 0.875rem;
  font-weight: 500;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.submit-btn:hover {
  opacity: 0.9;
}

.center-stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2rem;
  width: 80px;
}

.vs-badge {
  font-size: 1.25rem;
  font-weight: 700;
  color: var(--text-muted);
}

.judge-area {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
}

.judge-label {
  font-size: 0.75rem;
  color: var(--text-muted);
}

.judge-btn {
  padding: 0.5rem 0.75rem;
  border: 1px solid var(--border-color);
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.75rem;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.judge-btn:hover {
  border-color: var(--accent-purple);
  color: var(--accent-purple);
}
</style>
