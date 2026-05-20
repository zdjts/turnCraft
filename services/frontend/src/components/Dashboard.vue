<template>
  <div class="dashboard">
    <header class="dashboard-header">
      <div class="logo">
        <span class="logo-icon">◈</span>
        <span class="logo-text">回合制对局平台</span>
      </div>
      <nav class="game-selector">
        <button 
          v-for="game in games" 
          :key="game.id"
          :class="['game-tab', { active: currentGame === game.id }]"
          @click="selectGame(game.id)"
        >
          {{ game.name }}
        </button>
      </nav>
      <div class="header-actions">
        <span class="status-indicator"></span>
        <span class="status-text">在线</span>
      </div>
    </header>

    <main class="dashboard-main">
      <aside class="sidebar">
        <div class="sidebar-section">
          <h3>房间信息</h3>
          <div class="info-card">
            <div class="info-row">
              <span class="label">房间ID</span>
              <span class="value">{{ roomInfo.id }}</span>
            </div>
            <div class="info-row">
              <span class="label">游戏类型</span>
              <span class="value">{{ currentGameName }}</span>
            </div>
            <div class="info-row">
              <span class="label">当前回合</span>
              <span class="value">{{ turnInfo }}</span>
            </div>
          </div>
        </div>

        <div class="sidebar-section">
          <h3>参与者</h3>
          <div class="players-list">
            <div 
              v-for="player in players" 
              :key="player.id"
              :class="['player-card', { active: player.isCurrentTurn, winner: player.isWinner }]"
            >
              <div class="player-avatar" :style="{ background: player.color }">
                {{ player.name[0] }}
              </div>
              <div class="player-info">
                <span class="player-name">{{ player.name }}</span>
                <span class="player-role">{{ player.role }}</span>
              </div>
              <div v-if="player.isCurrentTurn" class="turn-indicator">进行中</div>
            </div>
          </div>
        </div>
      </aside>

      <section class="game-area">
        <GameContainer 
          :game-type="currentGame" 
          :game-state="gameState"
          @action="handleGameAction"
        />
      </section>
    </main>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue'
import GameContainer from './GameContainer.vue'

const games = [
  { id: 'tictactoe', name: '井字棋' },
  { id: 'debate', name: '林肯辩论' },
]

const currentGame = ref('tictactoe')

const roomInfo = ref({
  id: 'ROOM-001',
  status: '进行中',
})

const players = ref([
  { id: 'player1', name: '玩家X', role: 'X', color: '#4a9eff', isCurrentTurn: true, isWinner: false },
  { id: 'player2', name: '玩家O', role: 'O', color: '#00d4aa', isCurrentTurn: false, isWinner: false },
])

const gameState = ref({
  board: [
    ['', '', ''],
    ['', '', ''],
    ['', '', ''],
  ],
  winner: null,
  isDraw: false,
})

const currentGameName = computed(() => {
  const game = games.find(g => g.id === currentGame.value)
  return game ? game.name : ''
})

const turnInfo = computed(() => {
  return gameState.value.winner 
    ? '已结束' 
    : gameState.value.isDraw 
      ? '平局' 
      : `第 ${Math.floor(gameState.value.board.flat().filter(c => c).length / 2) + 1} 回合`
})

function selectGame(gameId) {
  currentGame.value = gameId
}

function handleGameAction(action) {
  console.log('Game action:', action)
}
</script>

<style scoped>
.dashboard {
  display: flex;
  flex-direction: column;
  min-height: 100vh;
}

.dashboard-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem 2rem;
  background: rgba(26, 35, 50, 0.8);
  backdrop-filter: blur(12px);
  border-bottom: 1px solid var(--border-color);
}

.logo {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.logo-icon {
  font-size: 1.75rem;
  color: var(--accent-cyan);
}

.logo-text {
  font-size: 1.25rem;
  font-weight: 600;
  background: linear-gradient(90deg, var(--accent-cyan), var(--accent-blue));
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
}

.game-selector {
  display: flex;
  gap: 0.5rem;
  background: var(--bg-tertiary);
  padding: 0.25rem;
  border-radius: 12px;
}

.game-tab {
  padding: 0.625rem 1.25rem;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.875rem;
  font-weight: 500;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.game-tab:hover {
  color: var(--text-primary);
}

.game-tab.active {
  background: var(--accent-blue);
  color: white;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.status-indicator {
  width: 8px;
  height: 8px;
  background: var(--accent-cyan);
  border-radius: 50%;
  animation: pulse 2s infinite;
}

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.5; }
}

.status-text {
  font-size: 0.875rem;
  color: var(--text-secondary);
}

.dashboard-main {
  display: flex;
  flex: 1;
  padding: 1.5rem;
  gap: 1.5rem;
}

.sidebar {
  width: 280px;
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.sidebar-section h3 {
  font-size: 0.75rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--text-muted);
  margin-bottom: 0.75rem;
}

.info-card {
  background: var(--bg-secondary);
  border-radius: 12px;
  padding: 1rem;
  border: 1px solid var(--border-color);
}

.info-row {
  display: flex;
  justify-content: space-between;
  padding: 0.5rem 0;
  border-bottom: 1px solid var(--border-color);
}

.info-row:last-child {
  border-bottom: none;
}

.info-row .label {
  color: var(--text-secondary);
  font-size: 0.875rem;
}

.info-row .value {
  color: var(--text-primary);
  font-size: 0.875rem;
  font-weight: 500;
}

.players-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.player-card {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.75rem;
  background: var(--bg-secondary);
  border-radius: 12px;
  border: 1px solid var(--border-color);
  transition: all 0.2s ease;
}

.player-card.active {
  border-color: var(--accent-blue);
  box-shadow: 0 0 20px rgba(74, 158, 255, 0.15);
}

.player-card.winner {
  border-color: var(--accent-cyan);
  box-shadow: 0 0 20px rgba(0, 212, 170, 0.2);
}

.player-avatar {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 600;
  color: white;
  font-size: 1rem;
}

.player-info {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.player-name {
  font-weight: 500;
  font-size: 0.875rem;
}

.player-role {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.turn-indicator {
  font-size: 0.625rem;
  padding: 0.25rem 0.5rem;
  background: var(--accent-blue);
  color: white;
  border-radius: 4px;
  font-weight: 600;
}

.game-area {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
}

@media (max-width: 768px) {
  .dashboard-main {
    flex-direction: column;
  }
  
  .sidebar {
    width: 100%;
    flex-direction: row;
    overflow-x: auto;
  }
  
  .sidebar-section {
    min-width: 200px;
  }
}
</style>
