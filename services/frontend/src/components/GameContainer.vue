<template>
  <section class="game-container">
    <div class="game-frame">
      <header class="game-frame__header">
        <div class="header-copy">
          <p class="eyebrow">Dynamic Game Surface</p>
          <h2>{{ currentMeta.title }}</h2>
          <p class="subtitle">{{ currentMeta.subtitle }}</p>
        </div>

        <div class="header-state">
          <span class="state-badge">{{ currentMeta.badge }}</span>
          <span class="state-pill">{{ statusText }}</span>
        </div>
      </header>

      <div class="game-frame__body">
        <component
          :is="gameComponent"
          :key="gameType"
          :game-state="gameState"
          @action="emit('action', $event)"
        />
      </div>
    </div>
  </section>
</template>

<script setup>
import { computed } from 'vue'
import TicTacToeBoard from './games/TicTacToeBoard.vue'
import DebatePanel from './games/DebatePanel.vue'

const props = defineProps({
  gameType: {
    type: String,
    required: true,
  },
  gameState: {
    type: Object,
    default: () => ({}),
  },
})

const emit = defineEmits(['action'])

const gameComponents = {
  tictactoe: TicTacToeBoard,
  debate: DebatePanel,
}

const gameMeta = {
  tictactoe: {
    title: '井字棋',
    subtitle: '经典九宫格顺序回合对局，强调清晰落子、胜负判断与节奏感。',
    badge: '策略对局',
  },
  debate: {
    title: '林肯辩论',
    subtitle: '正反双方按轮次交替发言，适合展示顺序推进与发言记录。',
    badge: '辩论模式',
  },
}

const gameComponent = computed(() => {
  return gameComponents[props.gameType] || TicTacToeBoard
})

const currentMeta = computed(() => {
  return gameMeta[props.gameType] || gameMeta.tictactoe
})

const statusText = computed(() => {
  if (props.gameType === 'tictactoe') {
    if (props.gameState?.winner) {
      return `${props.gameState.winner} 获胜`
    }

    if (props.gameState?.isDraw) {
      return '平局结束'
    }

    return `轮到 ${props.gameState?.nextPlayer || 'X'}`
  }

  if (props.gameType === 'debate') {
    if (props.gameState?.finished) {
      return '辩论已结束'
    }

    const round = props.gameState?.round || 1
    const side = props.gameState?.currentTurn === 'con' ? '反方发言' : '正方发言'
    return `第 ${round} 轮 · ${side}`
  }

  return '准备就绪'
})
</script>

<style scoped>
.game-container {
  width: 100%;
  min-width: 0;
  display: flex;
  align-items: stretch;
}

.game-frame {
  width: 100%;
  display: flex;
  flex-direction: column;
  border-radius: var(--radius-xl);
  background:
    linear-gradient(180deg, rgba(18, 27, 42, 0.96), rgba(10, 16, 28, 0.98)),
    rgba(255, 255, 255, 0.02);
  border: 1px solid var(--border-color);
  box-shadow: var(--shadow-lg);
  overflow: hidden;
}

.game-frame__header {
  display: flex;
  justify-content: space-between;
  gap: 1.2rem;
  padding: 1.25rem 1.25rem 1rem;
  border-bottom: 1px solid rgba(155, 174, 201, 0.1);
}

.header-copy {
  min-width: 0;
}

.eyebrow {
  margin: 0 0 0.35rem;
  color: var(--accent-cyan);
  font-size: 0.75rem;
  letter-spacing: 0.14em;
  text-transform: uppercase;
}

.header-copy h2 {
  margin: 0;
  font-size: 1.55rem;
  line-height: 1.1;
  letter-spacing: -0.02em;
}

.subtitle {
  margin: 0.5rem 0 0;
  color: var(--text-secondary);
  line-height: 1.65;
  max-width: 46rem;
}

.header-state {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 0.5rem;
  justify-content: center;
}

.state-badge,
.state-pill {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  white-space: nowrap;
  border-radius: 999px;
  font-size: 0.8rem;
}

.state-badge {
  padding: 0.35rem 0.6rem;
  background: rgba(110, 168, 255, 0.08);
  border: 1px solid rgba(110, 168, 255, 0.2);
  color: var(--text-secondary);
}

.state-pill {
  padding: 0.45rem 0.75rem;
  background: rgba(93, 228, 207, 0.08);
  border: 1px solid rgba(93, 228, 207, 0.2);
  color: var(--text-primary);
}

.game-frame__body {
  padding: 1.25rem;
  min-width: 0;
}

@media (max-width: 720px) {
  .game-frame__header {
    flex-direction: column;
    align-items: stretch;
  }

  .header-state {
    align-items: flex-start;
  }
}
</style>
