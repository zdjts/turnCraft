<template>
  <div class="ttt-wrapper card">
    <div class="ttt-status">
      <template v-if="state">
        <span v-if="isMyTurn && !state.winner" class="status-turn">轮到你了</span>
        <span v-else-if="!state.winner" class="status-wait">
          等待对手：{{ state.current_actor_id }}
        </span>
        <span v-if="state.winner" class="status-winner">
          {{ state.winner === actorId ? '🎉 你赢了！' : `${state.winner} 获胜` }}
        </span>
      </template>
      <span v-else class="status-wait">等待游戏状态...</span>
    </div>

    <div class="ttt-board" :class="{ disabled: !isMyTurn || !!state?.winner }">
      <button
        v-for="(cell, index) in board"
        :key="index"
        class="ttt-cell"
        :class="{
          'cell-x': cell === 'X',
          'cell-o': cell === 'O',
          'cell-empty': cell === null,
          'cell-win': winningCells.includes(index)
        }"
        :disabled="cell !== null || !isMyTurn || !!state?.winner || !connected"
        :aria-label="`格子 ${index + 1}，${cell ?? '空'}`"
        @click="handleClick(index)"
      >
        {{ cell ?? '' }}
      </button>
    </div>

    <div class="ttt-legend">
      <span v-if="mySymbol" class="legend-item">
        你是：<strong :class="mySymbol === 'X' ? 'cell-x' : 'cell-o'">{{ mySymbol }}</strong>
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { TicTacToeState, TicTacToeAction, TicTacToeCell } from '@/types'

const props = defineProps<{
  state: TicTacToeState | null
  actorId: string
  connected: boolean
}>()

const emit = defineEmits<{
  (e: 'action', action: TicTacToeAction): void
}>()

// Derive a flat 9-cell board from state (state.board is already flat 0-8)
const board = computed<TicTacToeCell[]>(() => {
  if (!props.state) return Array(9).fill(null)
  return props.state.board
})

const isMyTurn = computed(
  () => props.state?.current_actor_id === props.actorId && props.connected
)

// Determine which symbol this actor plays by checking the board history isn't
// available here, so we infer: if it's our turn and board is empty we're X,
// otherwise look for our moves. Simpler: the server should tell us, but as a
// fallback we check parity of filled cells.
const mySymbol = computed<'X' | 'O' | null>(() => {
  if (!props.state) return null
  const filled = props.state.board.filter((c) => c !== null).length
  // X always goes first; if it's our turn and filled is even, we're X
  if (props.state.current_actor_id === props.actorId) {
    return filled % 2 === 0 ? 'X' : 'O'
  }
  return filled % 2 === 0 ? 'O' : 'X'
})

// Highlight winning line
const LINES = [
  [0, 1, 2], [3, 4, 5], [6, 7, 8],
  [0, 3, 6], [1, 4, 7], [2, 5, 8],
  [0, 4, 8], [2, 4, 6]
]

const winningCells = computed<number[]>(() => {
  if (!props.state?.winner) return []
  const b = props.state.board
  for (const line of LINES) {
    const [a, c, d] = line
    if (b[a] && b[a] === b[c] && b[a] === b[d]) return line
  }
  return []
})

function handleClick(index: number) {
  if (!isMyTurn.value || board.value[index] !== null) return
  emit('action', { actor_id: props.actorId, position: index })
}
</script>

<style scoped>
.ttt-wrapper {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1.25rem;
  padding: 2rem;
}

.ttt-status {
  font-size: 1.05rem;
  font-weight: 600;
  min-height: 1.5rem;
}

.status-turn {
  color: var(--color-success);
}

.status-wait {
  color: var(--color-text-muted);
}

.status-winner {
  color: var(--color-warning);
}

.ttt-board {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
  width: min(360px, 90vw);
}

.ttt-board.disabled .ttt-cell.cell-empty {
  cursor: default;
}

.ttt-cell {
  aspect-ratio: 1;
  font-size: 2.2rem;
  font-weight: 800;
  background: var(--color-bg);
  border: 2px solid var(--color-border);
  border-radius: var(--radius);
  color: var(--color-text);
  transition: background 0.15s, border-color 0.15s;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0;
}

.ttt-cell.cell-empty:not(:disabled):hover {
  background: var(--color-border);
  border-color: var(--color-primary);
}

.ttt-cell.cell-x {
  color: var(--color-primary);
}

.ttt-cell.cell-o {
  color: var(--color-warning);
}

.ttt-cell.cell-win {
  border-color: var(--color-success);
  background: rgba(72, 187, 120, 0.1);
}

.ttt-legend {
  font-size: 0.9rem;
  color: var(--color-text-muted);
}

.legend-item strong.cell-x {
  color: var(--color-primary);
}

.legend-item strong.cell-o {
  color: var(--color-warning);
}
</style>
