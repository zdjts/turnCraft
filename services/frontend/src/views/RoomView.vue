<template>
  <div class="room-view">
    <div class="room-header">
      <RouterLink to="/" class="back-link">← 返回大厅</RouterLink>
      <div class="room-meta">
        <span class="room-id-label">房间：{{ roomId }}</span>
        <span :class="['conn-dot', connected ? 'conn-on' : 'conn-off']">
          {{ connected ? '已连接' : '未连接' }}
        </span>
      </div>
    </div>

    <p v-if="wsError" class="error-msg">{{ wsError }}</p>

    <div v-if="gameType === 'tictactoe'" class="game-area">
      <TicTacToe
        :state="tttState"
        :actor-id="actorId"
        :connected="connected"
        @action="sendTttAction"
      />
    </div>

    <div v-else-if="gameType === 'lincoln'" class="game-area">
      <Debate
        :state="debateState"
        :actor-id="actorId"
        :connected="connected"
        @action="sendDebateAction"
      />
    </div>

    <div v-else class="card">
      <p class="muted">正在加载游戏...</p>
    </div>

    <div v-if="gameOver" class="card game-over-banner">
      <h2>🎉 游戏结束</h2>
      <p v-if="winner">获胜者：{{ winner }}</p>
      <RouterLink to="/" class="btn-primary" style="display:inline-block;margin-top:1rem">
        返回大厅
      </RouterLink>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute, RouterLink } from 'vue-router'
import { useWebSocket } from '@/composables/useWebSocket'
import TicTacToe from '@/components/TicTacToe.vue'
import Debate from '@/components/Debate.vue'
import type {
  WsMessage,
  TicTacToeState,
  TicTacToeAction,
  DebateState,
  DebateAction,
  GameType
} from '@/types'

const props = defineProps<{ roomId: string }>()

const route = useRoute()
const actorId = (route.query.actor_id as string) ?? ''

const gameType = ref<GameType | null>(null)
const gameOver = ref(false)
const winner = ref<string | null>(null)

const tttState = ref<TicTacToeState | null>(null)
const debateState = ref<DebateState | null>(null)

const { connected, error: wsError, connect, send, onMessage } = useWebSocket(
  props.roomId,
  actorId
)

onMessage((msg: WsMessage) => {
  if (msg.kind === 'state') {
    const payload = msg.payload as { game_type: GameType; state: unknown }
    gameType.value = payload.game_type
    if (payload.game_type === 'tictactoe') {
      tttState.value = payload.state as TicTacToeState
    } else if (payload.game_type === 'lincoln') {
      debateState.value = payload.state as DebateState
    }
  } else if (msg.kind === 'over') {
    const payload = msg.payload as { winner?: string; state?: unknown; game_type?: GameType }
    gameOver.value = true
    winner.value = payload.winner ?? null
    // update final state if provided
    if (payload.game_type === 'tictactoe' && payload.state) {
      tttState.value = payload.state as TicTacToeState
    } else if (payload.game_type === 'lincoln' && payload.state) {
      debateState.value = payload.state as DebateState
    }
  }
})

function sendTttAction(action: TicTacToeAction) {
  send({ kind: 'action', payload: action })
}

function sendDebateAction(action: DebateAction) {
  send({ kind: 'action', payload: action })
}

onMounted(() => {
  connect()
})
</script>

<style scoped>
.room-view {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.room-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.75rem;
}

.back-link {
  font-size: 0.95rem;
}

.room-meta {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.room-id-label {
  font-family: monospace;
  color: var(--color-text-muted);
  font-size: 0.9rem;
}

.conn-dot {
  font-size: 0.8rem;
  font-weight: 600;
  padding: 0.2rem 0.65rem;
  border-radius: 999px;
}

.conn-on {
  background: rgba(72, 187, 120, 0.15);
  color: var(--color-success);
}

.conn-off {
  background: rgba(252, 129, 129, 0.15);
  color: var(--color-danger);
}

.game-area {
  width: 100%;
}

.game-over-banner {
  text-align: center;
  padding: 2rem;
}

.game-over-banner h2 {
  font-size: 1.6rem;
  margin-bottom: 0.5rem;
}

.muted {
  color: var(--color-text-muted);
}
</style>
