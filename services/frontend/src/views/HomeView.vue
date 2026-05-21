<template>
  <div class="home">
    <section class="hero">
      <h1>回合制对战平台</h1>
      <p class="subtitle">选择游戏类型，创建房间，开始对战</p>
    </section>

    <!-- Create Room -->
    <section class="card create-card">
      <h2>创建房间</h2>
      <form class="create-form" @submit.prevent="handleCreate">
        <div class="form-row">
          <label for="game-type">游戏类型</label>
          <select id="game-type" v-model="form.game_type">
            <option value="tictactoe">井字棋 (TicTacToe)</option>
            <option value="lincoln">林肯辩论 (Lincoln Debate)</option>
          </select>
        </div>

        <div class="form-row">
          <label for="actor-id">你的 ID</label>
          <input
            id="actor-id"
            v-model="form.actor_id"
            type="text"
            placeholder="输入你的玩家 ID"
            required
            maxlength="32"
          />
        </div>

        <div class="form-row">
          <label for="actor-kind">参与者类型</label>
          <select id="actor-kind" v-model="form.actor_kind">
            <option value="Human">人类玩家</option>
            <option value="Ai">AI 玩家</option>
          </select>
        </div>

        <p v-if="store.error" class="error-msg">{{ store.error }}</p>

        <button type="submit" class="btn-primary" :disabled="store.loading">
          {{ store.loading ? '创建中...' : '创建房间' }}
        </button>
      </form>
    </section>

    <!-- Room List -->
    <section class="room-list-section">
      <div class="section-header">
        <h2>现有房间</h2>
        <button class="btn-secondary" :disabled="store.loading" @click="store.fetchRooms()">
          刷新
        </button>
      </div>

      <p v-if="store.loading" class="muted">加载中...</p>
      <p v-else-if="store.rooms.length === 0" class="muted">暂无房间，快来创建一个吧</p>

      <ul v-else class="room-list">
        <li
          v-for="room in store.rooms"
          :key="room.room_id"
          class="card room-item"
          @click="joinRoom(room.room_id)"
        >
          <div class="room-info">
            <span class="room-id">{{ room.room_id }}</span>
            <span class="game-badge">{{ gameLabel(room.game_type) }}</span>
          </div>
          <div class="room-actors">
            <span
              v-for="actor in room.actors"
              :key="actor.id"
              :class="['tag', actor.kind === 'Human' ? 'tag-human' : 'tag-ai']"
            >
              {{ actor.id }} ({{ actor.kind }})
            </span>
          </div>
          <span class="join-hint">点击加入 →</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<script setup lang="ts">
import { reactive, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useRoomStore } from '@/stores/room'
import type { GameType, ActorKind } from '@/types'

const router = useRouter()
const store = useRoomStore()

const form = reactive<{
  game_type: GameType
  actor_id: string
  actor_kind: ActorKind
}>({
  game_type: 'tictactoe',
  actor_id: '',
  actor_kind: 'Human'
})

onMounted(() => {
  store.fetchRooms()
})

async function handleCreate() {
  const roomId = await store.createRoom({ ...form })
  if (roomId) {
    router.push({ name: 'room', params: { roomId }, query: { actor_id: form.actor_id } })
  }
}

function joinRoom(roomId: string) {
  const actorId = prompt('输入你的玩家 ID 以加入房间：')
  if (actorId?.trim()) {
    router.push({ name: 'room', params: { roomId }, query: { actor_id: actorId.trim() } })
  }
}

function gameLabel(type: GameType): string {
  return type === 'tictactoe' ? '井字棋' : '林肯辩论'
}
</script>

<style scoped>
.home {
  display: flex;
  flex-direction: column;
  gap: 2rem;
}

.hero {
  text-align: center;
  padding: 2rem 0 1rem;
}

.hero h1 {
  font-size: 2.2rem;
  font-weight: 800;
  margin-bottom: 0.5rem;
}

.subtitle {
  color: var(--color-text-muted);
  font-size: 1.05rem;
}

.create-card h2 {
  margin-bottom: 1.25rem;
  font-size: 1.2rem;
}

.create-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  max-width: 420px;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.form-row label {
  font-size: 0.88rem;
  color: var(--color-text-muted);
}

.form-row input,
.form-row select {
  width: 100%;
}

.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 1rem;
}

.section-header h2 {
  font-size: 1.2rem;
}

.muted {
  color: var(--color-text-muted);
  font-size: 0.95rem;
}

.room-list {
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.room-item {
  display: flex;
  align-items: center;
  gap: 1rem;
  cursor: pointer;
  transition: border-color 0.2s;
  flex-wrap: wrap;
}

.room-item:hover {
  border-color: var(--color-primary);
}

.room-info {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  flex: 1;
}

.room-id {
  font-family: monospace;
  font-size: 0.9rem;
  color: var(--color-text-muted);
}

.game-badge {
  background: rgba(108, 99, 255, 0.15);
  color: var(--color-primary);
  padding: 0.15rem 0.6rem;
  border-radius: 999px;
  font-size: 0.8rem;
  font-weight: 600;
}

.room-actors {
  display: flex;
  gap: 0.4rem;
  flex-wrap: wrap;
}

.join-hint {
  color: var(--color-text-muted);
  font-size: 0.85rem;
  margin-left: auto;
}
</style>
