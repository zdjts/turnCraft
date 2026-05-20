<template>
  <div class="tictactoe-board">
    <div class="board-header">
      <div>
        <p class="board-kicker">Classic Strategy Grid</p>
        <h3>井字棋</h3>
      </div>

      <div class="board-status">
        <span class="status-pill">{{ statusText }}</span>
        <span class="turn-pill">已落子 {{ moveCount }} / 9</span>
      </div>
    </div>

    <div class="board-grid" role="grid" aria-label="井字棋棋盘">
      <button
        v-for="(cell, index) in flatBoard"
        :key="index"
        :class="['cell', { 'cell-x': cell === 'X', 'cell-o': cell === 'O' }]"
        :disabled="Boolean(cell) || Boolean(winner) || isDraw"
        :aria-label="`第 ${Math.floor(index / 3) + 1} 行，第 ${(index % 3) + 1} 列`"
        @click="makeMove(index)"
      >
        <span v-if="cell" class="cell-mark">{{ cell }}</span>
        <span v-else class="cell-index">{{ index + 1 }}</span>
      </button>
    </div>

    <div class="board-footer">
      <div class="board-footer__meta">
        <span>当前执子：{{ winner || isDraw ? '—' : nextPlayer }}</span>
        <span>局面由父层状态统一管理</span>
      </div>

      <button class="reset-btn" @click="resetGame">重新开始</button>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue'

const props = defineProps({
  gameState: {
    type: Object,
    default: () => ({
      board: [
        ['', '', ''],
        ['', '', ''],
        ['', '', ''],
      ],
      winner: null,
      isDraw: false,
      nextPlayer: 'X',
      turnCount: 0,
    }),
  },
})

const emit = defineEmits(['action'])

const board = computed(() => {
  const source = props.gameState?.board

  if (!Array.isArray(source) || source.length !== 3) {
    return [
      ['', '', ''],
      ['', '', ''],
      ['', '', ''],
    ]
  }

  return source
})

const flatBoard = computed(() => board.value.flat())
const winner = computed(() => props.gameState?.winner ?? null)
const isDraw = computed(() => Boolean(props.gameState?.isDraw))
const nextPlayer = computed(() => props.gameState?.nextPlayer || 'X')
const moveCount = computed(() => props.gameState?.turnCount ?? flatBoard.value.filter(Boolean).length)

const statusText = computed(() => {
  if (winner.value) {
    return `${winner.value} 获胜`
  }

  if (isDraw.value) {
    return '平局结束'
  }

  return `轮到 ${nextPlayer.value}`
})

function makeMove(index) {
  if (winner.value || isDraw.value) return

  const row = Math.floor(index / 3)
  const col = index % 3

  emit('action', {
    type: 'move',
    row,
    col,
    player: nextPlayer.value,
  })
}

function resetGame() {
  emit('action', { type: 'reset' })
}
</script>

<style scoped>
.tictactoe-board {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 1.15rem;
  padding: 1.1rem;
  border-radius: var(--radius-xl);
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.03), rgba(255, 255, 255, 0.015));
  border: 1px solid rgba(155, 174, 201, 0.12);
}

.board-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 1rem;
}

.board-kicker {
  margin: 0 0 0.35rem;
  color: var(--accent-blue);
  font-size: 0.75rem;
  letter-spacing: 0.14em;
  text-transform: uppercase;
}

.board-header h3 {
  margin: 0;
  font-size: 1.35rem;
  letter-spacing: -0.02em;
}

.board-status {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 0.5rem;
}

.status-pill,
.turn-pill {
  padding: 0.45rem 0.7rem;
  border-radius: 999px;
  font-size: 0.8rem;
  white-space: nowrap;
}

.status-pill {
  background: rgba(110, 168, 255, 0.08);
  border: 1px solid rgba(110, 168, 255, 0.2);
  color: var(--text-primary);
}

.turn-pill {
  background: rgba(93, 228, 207, 0.08);
  border: 1px solid rgba(93, 228, 207, 0.2);
  color: var(--text-secondary);
}

.board-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.8rem;
  padding: 0.8rem;
  border-radius: var(--radius-xl);
  background: rgba(8, 14, 25, 0.58);
  border: 1px solid rgba(155, 174, 201, 0.1);
}

.cell {
  aspect-ratio: 1;
  border: 1px solid rgba(155, 174, 201, 0.12);
  border-radius: 18px;
  background:
    linear-gradient(180deg, rgba(23, 34, 54, 0.95), rgba(13, 20, 31, 0.95));
  color: var(--text-primary);
  display: grid;
  place-items: center;
  cursor: pointer;
  transition:
    transform 0.18s ease,
    border-color 0.18s ease,
    background 0.18s ease,
    box-shadow 0.18s ease;
  position: relative;
  overflow: hidden;
}

.cell:hover:not(:disabled) {
  transform: translateY(-2px);
  border-color: rgba(110, 168, 255, 0.38);
  box-shadow: 0 14px 24px rgba(0, 0, 0, 0.18);
}

.cell:disabled {
  cursor: not-allowed;
  opacity: 0.95;
}

.cell-mark {
  font-size: clamp(2.1rem, 4vw, 3rem);
  font-weight: 800;
  letter-spacing: -0.08em;
}

.cell-index {
  color: rgba(168, 184, 205, 0.34);
  font-size: 0.9rem;
  font-weight: 600;
}

.cell-x .cell-mark {
  color: var(--accent-blue);
  text-shadow: 0 0 24px rgba(110, 168, 255, 0.24);
}

.cell-o .cell-mark {
  color: var(--accent-cyan);
  text-shadow: 0 0 24px rgba(93, 228, 207, 0.22);
}

.board-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 1rem;
}

.board-footer__meta {
  display: grid;
  gap: 0.35rem;
  color: var(--text-secondary);
  font-size: 0.85rem;
}

.reset-btn {
  border: 1px solid rgba(155, 174, 201, 0.16);
  background: rgba(255, 255, 255, 0.03);
  color: var(--text-primary);
  border-radius: 999px;
  padding: 0.7rem 1rem;
  cursor: pointer;
  transition:
    transform 0.18s ease,
    border-color 0.18s ease,
    background 0.18s ease;
}

.reset-btn:hover {
  transform: translateY(-1px);
  border-color: rgba(110, 168, 255, 0.35);
  background: rgba(110, 168, 255, 0.08);
}

@media (max-width: 720px) {
  .board-header,
  .board-footer {
    flex-direction: column;
    align-items: stretch;
  }

  .board-status {
    align-items: flex-start;
  }
}
</style>
