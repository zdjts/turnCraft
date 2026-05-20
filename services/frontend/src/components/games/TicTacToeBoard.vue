<template>
  <div class="tictactoe-board">
    <div class="board-header">
      <h2>井字棋</h2>
      <span v-if="winner" class="winner-text">
        {{ winner === 'X' ? '玩家X' : '玩家O' }} 获胜！
      </span>
      <span v-else-if="isDraw" class="draw-text">平局！</span>
    </div>
    
    <div class="board-grid">
      <button
        v-for="(cell, index) in flatBoard"
        :key="index"
        :class="['cell', { 'cell-x': cell === 'X', 'cell-o': cell === 'O' }]"
        :disabled="!!cell || !!winner || !!isDraw"
        @click="makeMove(index)"
      >
        <span v-if="cell" class="cell-mark">{{ cell }}</span>
      </button>
    </div>

    <div class="board-footer">
      <button class="reset-btn" @click="resetGame">重新开始</button>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'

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
    }),
  },
})

const emit = defineEmits(['action'])

const board = ref([
  ['', '', ''],
  ['', '', ''],
  ['', '', ''],
])

const currentPlayer = ref('X')
const winner = ref(null)
const isDraw = ref(false)

const flatBoard = computed(() => board.value.flat())

function makeMove(index) {
  const row = Math.floor(index / 3)
  const col = index % 3

  if (board.value[row][col] || winner.value || isDraw.value) return

  board.value[row][col] = currentPlayer.value

  const result = checkWinner()
  if (result) {
    winner.value = result
  } else if (isBoardFull()) {
    isDraw.value = true
  } else {
    currentPlayer.value = currentPlayer.value === 'X' ? 'O' : 'X'
  }

  emit('action', { type: 'move', row, col, player: currentPlayer.value })
}

function checkWinner() {
  const b = board.value

  for (let i = 0; i < 3; i++) {
    if (b[i][0] && b[i][0] === b[i][1] && b[i][1] === b[i][2]) {
      return b[i][0]
    }
  }

  for (let j = 0; j < 3; j++) {
    if (b[0][j] && b[0][j] === b[1][j] && b[1][j] === b[2][j]) {
      return b[0][j]
    }
  }

  if (b[0][0] && b[0][0] === b[1][1] && b[1][1] === b[2][2]) {
    return b[0][0]
  }
  if (b[0][2] && b[0][2] === b[1][1] && b[1][1] === b[2][0]) {
    return b[0][2]
  }

  return null
}

function isBoardFull() {
  return board.value.flat().every(cell => cell !== '')
}

function resetGame() {
  board.value = [
    ['', '', ''],
    ['', '', ''],
    ['', '', ''],
  ]
  currentPlayer.value = 'X'
  winner.value = null
  isDraw.value = false
}
</script>

<style scoped>
.tictactoe-board {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1.5rem;
  padding: 2rem;
  background: var(--bg-secondary);
  border-radius: 20px;
  border: 1px solid var(--border-color);
  box-shadow: var(--shadow-lg);
}

.board-header {
  text-align: center;
}

.board-header h2 {
  font-size: 1.5rem;
  font-weight: 600;
  margin-bottom: 0.5rem;
}

.winner-text {
  display: block;
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--accent-cyan);
}

.draw-text {
  display: block;
  font-size: 1.125rem;
  font-weight: 500;
  color: var(--accent-orange);
}

.board-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
  padding: 12px;
  background: var(--bg-tertiary);
  border-radius: 16px;
}

.cell {
  width: 80px;
  height: 80px;
  border: none;
  background: var(--bg-secondary);
  border-radius: 12px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s ease;
}

.cell:hover:not(:disabled) {
  background: var(--bg-primary);
  transform: scale(1.02);
}

.cell:disabled {
  cursor: not-allowed;
}

.cell-mark {
  font-size: 2.5rem;
  font-weight: 700;
}

.cell-x .cell-mark {
  color: var(--accent-blue);
}

.cell-o .cell-mark {
  color: var(--accent-cyan);
}

.board-footer {
  margin-top: 0.5rem;
}

.reset-btn {
  padding: 0.75rem 1.5rem;
  border: none;
  background: var(--bg-tertiary);
  color: var(--text-primary);
  font-size: 0.875rem;
  font-weight: 500;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.reset-btn:hover {
  background: var(--accent-blue);
}
</style>
