<template>
  <div class="dashboard">
    <header class="topbar">
      <div class="brand">
        <div class="brand-mark">◈</div>
        <div class="brand-copy">
          <p class="brand-kicker">顺序回合制多功能对局平台</p>
          <h1>统一外壳，动态适配所有游戏类型</h1>
        </div>
      </div>

      <div class="topbar-right">
        <div class="status-chip">
          <span class="status-dot"></span>
          在线
        </div>

        <nav class="game-tabs" aria-label="游戏切换">
          <button
            v-for="game in games"
            :key="game.id"
            :class="['game-tab', { active: currentGame === game.id }]"
            @click="selectGame(game.id)"
          >
            {{ game.name }}
          </button>
        </nav>
      </div>
    </header>

    <section class="hero">
      <div class="hero-copy">
        <p class="section-label">Dashboard App / Full Screen / Modular Surface</p>
        <h2>{{ currentGameConfig.name }}</h2>
        <p class="hero-description">
          {{ currentGameConfig.description }}
        </p>
      </div>

      <div class="hero-metrics">
        <article
          v-for="card in overviewCards"
          :key="card.label"
          class="metric-card"
        >
          <span class="metric-label">{{ card.label }}</span>
          <strong class="metric-value">{{ card.value }}</strong>
          <span class="metric-hint">{{ card.hint }}</span>
        </article>
      </div>
    </section>

    <main class="workspace">
      <aside class="rail rail-left">
        <section class="panel">
          <div class="panel-head">
            <h3>房间总览</h3>
            <span class="panel-pill">{{ currentGameConfig.tag }}</span>
          </div>

          <div class="info-grid">
            <div class="info-row">
              <span class="info-label">房间ID</span>
              <span class="info-value">{{ roomInfo.id }}</span>
            </div>
            <div class="info-row">
              <span class="info-label">连接状态</span>
              <span class="info-value">{{ roomInfo.status }}</span>
            </div>
            <div class="info-row">
              <span class="info-label">当前模式</span>
              <span class="info-value">{{ currentGameConfig.name }}</span>
            </div>
            <div class="info-row">
              <span class="info-label">回合状态</span>
              <span class="info-value">{{ currentTurnLabel }}</span>
            </div>
          </div>
        </section>

        <section class="panel">
          <div class="panel-head">
            <h3>参与者</h3>
            <span class="panel-pill">{{ participants.length }} 位</span>
          </div>

          <div class="participant-list">
            <article
              v-for="player in participants"
              :key="player.id"
              :class="[
                'participant-card',
                { active: player.active, winner: player.winner }
              ]"
            >
              <div class="participant-avatar" :style="{ background: player.color }">
                {{ player.name.slice(0, 1) }}
              </div>

              <div class="participant-copy">
                <div class="participant-name-row">
                  <span class="participant-name">{{ player.name }}</span>
                  <span class="participant-role">{{ player.role }}</span>
                </div>
                <span class="participant-status">{{ player.status }}</span>
              </div>
            </article>
          </div>
        </section>
      </aside>

      <section class="stage">
        <GameContainer
          :game-type="currentGame"
          :game-state="currentGameState"
          @action="handleGameAction"
        />
      </section>

      <aside class="rail rail-right">
        <section class="panel">
          <div class="panel-head">
            <h3>实时日志</h3>
            <span class="panel-pill">Live</span>
          </div>

          <div class="activity-list">
            <article
              v-for="item in activityLog"
              :key="item.id"
              class="activity-item"
            >
              <div class="activity-topline">
                <span class="activity-title">{{ item.title }}</span>
                <span class="activity-time">{{ formatTime(item.time) }}</span>
              </div>
              <p class="activity-detail">{{ item.detail }}</p>
            </article>
          </div>
        </section>

        <section class="panel">
          <div class="panel-head">
            <h3>设计原则</h3>
            <span class="panel-pill">Shell</span>
          </div>

          <ul class="design-list">
            <li>统一外壳承载所有游戏，内容层仅负责各自规则与交互。</li>
            <li>动态组件按 gameType 切换，避免重复布局和风格割裂。</li>
            <li>状态驱动渲染，适配顺序回合制、多参与者、不同界面形态。</li>
          </ul>
        </section>
      </aside>
    </main>
  </div>
</template>

<script setup>
import { computed, ref } from 'vue'
import GameContainer from './GameContainer.vue'

const games = [
  {
    id: 'tictactoe',
    name: '井字棋',
    tag: '策略对局',
    description: '经典九宫格回合制对局，强调一步一回合的清晰节奏与胜负判断。',
  },
  {
    id: 'debate',
    name: '林肯辩论',
    tag: '辩论模式',
    description: '正反双方按轮次交替发言，适合展示顺序推进、发言记录与结束裁定。',
  },
]

const currentGame = ref('tictactoe')

const roomInfo = ref({
  id: 'ROOM-001',
  status: '已连接',
})

const gameStates = ref({
  tictactoe: {
    board: [
      ['', '', ''],
      ['', '', ''],
      ['', '', ''],
    ],
    winner: null,
    isDraw: false,
    nextPlayer: 'X',
    turnCount: 0,
  },
  debate: {
    round: 1,
    currentTurn: 'pro',
    finished: false,
    speeches: {
      pro: [],
      con: [],
    },
    transcript: [],
  },
})

const activityLog = ref([
  {
    id: 'boot-1',
    title: '控制台已启动',
    detail: '等待用户选择游戏类型。',
    time: new Date(),
  },
  {
    id: 'boot-2',
    title: '统一看板加载完成',
    detail: '所有游戏共用同一套视觉外壳与布局系统。',
    time: new Date(),
  },
])

const currentGameConfig = computed(() => {
  return games.find((game) => game.id === currentGame.value) ?? games[0]
})

const currentGameState = computed(() => {
  return gameStates.value[currentGame.value] ?? gameStates.value.tictactoe
})

const currentTurnLabel = computed(() => {
  const state = currentGameState.value

  if (currentGame.value === 'tictactoe') {
    if (state.winner) {
      return `${state.winner} 获胜`
    }

    if (state.isDraw) {
      return '平局结束'
    }

    return `轮到 ${state.nextPlayer}`
  }

  if (currentGame.value === 'debate') {
    if (state.finished) {
      return '辩论已结束'
    }

    return `第 ${state.round} 轮 · ${state.currentTurn === 'con' ? '反方发言' : '正方发言'}`
  }

  return '准备就绪'
})

const overviewCards = computed(() => {
  const state = currentGameState.value

  return [
    {
      label: '房间ID',
      value: roomInfo.value.id,
      hint: roomInfo.value.status,
    },
    {
      label: '当前模式',
      value: currentGameConfig.value.name,
      hint: currentGameConfig.value.description,
    },
    {
      label: '对局状态',
      value: currentTurnLabel.value,
      hint:
        currentGame.value === 'tictactoe'
          ? `已落子 ${state.turnCount}/9`
          : `已记录 ${state.transcript.length} 条发言`,
    },
  ]
})

const participants = computed(() => {
  const state = currentGameState.value

  if (currentGame.value === 'tictactoe') {
    return [
      {
        id: 'player-x',
        name: '玩家 X',
        role: '先手位',
        color: '#6ea8ff',
        active: !state.winner && !state.isDraw && state.nextPlayer === 'X',
        winner: state.winner === 'X',
        status: state.winner === 'X' ? '已获胜' : state.isDraw ? '平局' : '等待落子',
      },
      {
        id: 'player-o',
        name: '玩家 O',
        role: '后手位',
        color: '#5de4cf',
        active: !state.winner && !state.isDraw && state.nextPlayer === 'O',
        winner: state.winner === 'O',
        status: state.winner === 'O' ? '已获胜' : state.isDraw ? '平局' : '等待落子',
      },
    ]
  }

  return [
    {
      id: 'pro',
      name: '正方',
      role: 'Pro',
      color: '#6ea8ff',
      active: !state.finished && state.currentTurn === 'pro',
      winner: false,
      status: state.finished ? '辩论已结束' : state.currentTurn === 'pro' ? '当前发言' : '等待发言',
    },
    {
      id: 'con',
      name: '反方',
      role: 'Con',
      color: '#ffb86b',
      active: !state.finished && state.currentTurn === 'con',
      winner: false,
      status: state.finished ? '辩论已结束' : state.currentTurn === 'con' ? '当前发言' : '等待发言',
    },
    {
      id: 'judge',
      name: '裁判',
      role: 'Judge',
      color: '#b59cff',
      active: false,
      winner: false,
      status: state.finished ? '裁定完成' : '可随时结束辩论',
    },
  ]
})

function selectGame(gameId) {
  if (currentGame.value === gameId) return
  currentGame.value = gameId

  const selected = games.find((game) => game.id === gameId)
  pushActivity('切换游戏', `已切换至 ${selected?.name ?? gameId}。`)
}

function handleGameAction(action) {
  if (currentGame.value === 'tictactoe') {
    handleTicTacToeAction(action)
    return
  }

  if (currentGame.value === 'debate') {
    handleDebateAction(action)
  }
}

function handleTicTacToeAction(action) {
  const state = gameStates.value.tictactoe

  if (action.type === 'reset') {
    gameStates.value.tictactoe = {
      board: [
        ['', '', ''],
        ['', '', ''],
        ['', '', ''],
      ],
      winner: null,
      isDraw: false,
      nextPlayer: 'X',
      turnCount: 0,
    }

    pushActivity('重置井字棋', '棋盘已恢复到初始状态。')
    return
  }

  if (action.type !== 'move') {
    return
  }

  if (state.winner || state.isDraw) {
    return
  }

  const row = Number(action.row)
  const col = Number(action.col)

  if (!Number.isInteger(row) || !Number.isInteger(col)) {
    return
  }

  if (!state.board[row] || typeof state.board[row][col] === 'undefined') {
    return
  }

  if (state.board[row][col]) {
    return
  }

  const nextBoard = cloneBoard(state.board)
  const player = state.nextPlayer

  nextBoard[row][col] = player

  const winner = calculateWinner(nextBoard)

  state.board = nextBoard
  state.turnCount += 1

  if (winner) {
    state.winner = winner
    state.nextPlayer = null
    pushActivity('井字棋结束', `${winner} 完成连线，游戏结束。`)
    return
  }

  if (isBoardFull(nextBoard)) {
    state.isDraw = true
    state.nextPlayer = null
    pushActivity('井字棋平局', '棋盘已满，本局没有赢家。')
    return
  }

  state.nextPlayer = player === 'X' ? 'O' : 'X'
  pushActivity('井字棋落子', `${player} 落在第 ${row + 1} 行第 ${col + 1} 列。`)
}

function handleDebateAction(action) {
  const state = gameStates.value.debate

  if (action.type === 'end_debate') {
    if (state.finished) return

    state.finished = true
    state.currentTurn = null
    pushActivity('辩论结束', `第 ${state.round} 轮结束，进入裁定状态。`)
    return
  }

  if (action.type !== 'speech' || state.finished) {
    return
  }

  const side = action.side === 'con' ? 'con' : 'pro'
  const content = String(action.content ?? '').trim()

  if (!content) {
    return
  }

  state.speeches[side].push(content)
  state.transcript.push({
    side,
    content,
    round: state.round,
    time: new Date(),
  })

  pushActivity(`${side === 'pro' ? '正方' : '反方'}发言`, content.length > 28 ? `${content.slice(0, 28)}…` : content)

  if (side === 'pro') {
    state.currentTurn = 'con'
  } else {
    state.currentTurn = 'pro'
    state.round += 1
  }
}

function calculateWinner(board) {
  const lines = [
    [[0, 0], [0, 1], [0, 2]],
    [[1, 0], [1, 1], [1, 2]],
    [[2, 0], [2, 1], [2, 2]],
    [[0, 0], [1, 0], [2, 0]],
    [[0, 1], [1, 1], [2, 1]],
    [[0, 2], [1, 2], [2, 2]],
    [[0, 0], [1, 1], [2, 2]],
    [[0, 2], [1, 1], [2, 0]],
  ]

  for (const line of lines) {
    const [[r1, c1], [r2, c2], [r3, c3]] = line
    const first = board[r1][c1]

    if (first && first === board[r2][c2] && first === board[r3][c3]) {
      return first
    }
  }

  return null
}

function isBoardFull(board) {
  return board.flat().every((cell) => cell !== '')
}

function cloneBoard(board) {
  return board.map((row) => row.slice())
}

function pushActivity(title, detail) {
  activityLog.value.unshift({
    id: `${Date.now()}-${Math.random().toString(16).slice(2)}`,
    title,
    detail,
    time: new Date(),
  })

  activityLog.value = activityLog.value.slice(0, 6)
}

function formatTime(date) {
  return new Intl.DateTimeFormat('zh-CN', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  }).format(date)
}
</script>

<style scoped>
.dashboard {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  padding: 1.25rem;
}

.topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.25rem;
  padding: 1rem 1.25rem;
  background: var(--bg-surface);
  border: 1px solid var(--border-color);
  border-radius: var(--radius-xl);
  box-shadow: var(--shadow-md);
  backdrop-filter: blur(16px);
}

.brand {
  display: flex;
  align-items: center;
  gap: 0.95rem;
  min-width: 0;
}

.brand-mark {
  width: 3rem;
  height: 3rem;
  border-radius: 16px;
  display: grid;
  place-items: center;
  background:
    linear-gradient(145deg, rgba(110, 168, 255, 0.18), rgba(93, 228, 207, 0.08)),
    rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-strong);
  color: var(--accent-cyan);
  font-size: 1.15rem;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.05);
}

.brand-copy {
  min-width: 0;
}

.brand-kicker {
  margin: 0 0 0.2rem;
  color: var(--text-secondary);
  font-size: 0.8rem;
  letter-spacing: 0.12em;
  text-transform: uppercase;
}

.brand-copy h1 {
  margin: 0;
  font-size: clamp(1.1rem, 1.4vw, 1.5rem);
  font-weight: 700;
  letter-spacing: -0.02em;
}

.topbar-right {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.9rem;
  flex-wrap: wrap;
}

.status-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.55rem 0.85rem;
  border-radius: 999px;
  background: rgba(93, 228, 207, 0.08);
  border: 1px solid rgba(93, 228, 207, 0.22);
  color: var(--text-primary);
  font-size: 0.85rem;
}

.status-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 999px;
  background: var(--accent-cyan);
  box-shadow: 0 0 16px rgba(93, 228, 207, 0.45);
}

.game-tabs {
  display: flex;
  gap: 0.45rem;
  padding: 0.35rem;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-color);
}

.game-tab {
  border: 0;
  background: transparent;
  color: var(--text-secondary);
  padding: 0.65rem 1.05rem;
  border-radius: 999px;
  cursor: pointer;
  transition:
    transform 0.2s ease,
    background 0.2s ease,
    color 0.2s ease,
    box-shadow 0.2s ease;
}

.game-tab:hover {
  color: var(--text-primary);
  transform: translateY(-1px);
}

.game-tab.active {
  color: var(--text-primary);
  background: linear-gradient(135deg, rgba(110, 168, 255, 0.28), rgba(93, 228, 207, 0.16));
  box-shadow: 0 8px 24px rgba(110, 168, 255, 0.14);
}

.hero {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 1.25rem;
  padding: 1.5rem;
  border-radius: var(--radius-xl);
  background:
    linear-gradient(135deg, rgba(16, 25, 40, 0.88), rgba(10, 16, 28, 0.9)),
    rgba(255, 255, 255, 0.02);
  border: 1px solid var(--border-color);
  box-shadow: var(--shadow-md);
}

.hero-copy {
  max-width: 44rem;
}

.section-label {
  margin: 0 0 0.55rem;
  color: var(--accent-cyan);
  font-size: 0.78rem;
  letter-spacing: 0.18em;
  text-transform: uppercase;
}

.hero-copy h2 {
  margin: 0;
  font-size: clamp(1.7rem, 3vw, 2.6rem);
  line-height: 1.05;
  letter-spacing: -0.03em;
}

.hero-description {
  margin: 0.8rem 0 0;
  max-width: 42rem;
  color: var(--text-secondary);
  line-height: 1.7;
}

.hero-metrics {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.9rem;
  flex: 1;
  min-width: min(100%, 34rem);
}

.metric-card {
  padding: 1rem 1rem 0.95rem;
  border-radius: var(--radius-lg);
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-color);
  box-shadow: var(--shadow-sm);
}

.metric-label {
  display: block;
  color: var(--text-muted);
  font-size: 0.78rem;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.metric-value {
  display: block;
  margin-top: 0.55rem;
  font-size: 1.02rem;
  letter-spacing: -0.01em;
}

.metric-hint {
  display: block;
  margin-top: 0.4rem;
  color: var(--text-secondary);
  font-size: 0.82rem;
  line-height: 1.45;
}

.workspace {
  display: grid;
  grid-template-columns: 300px minmax(0, 1fr) 300px;
  gap: 1.25rem;
  flex: 1;
  min-height: 0;
}

.rail {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  min-width: 0;
}

.rail-left,
.rail-right {
  position: sticky;
  top: 1.25rem;
  align-self: start;
  height: fit-content;
}

.panel {
  padding: 1rem;
  border-radius: var(--radius-xl);
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  box-shadow: var(--shadow-md);
  backdrop-filter: blur(14px);
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8rem;
  margin-bottom: 1rem;
}

.panel-head h3 {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 650;
  letter-spacing: 0.02em;
}

.panel-pill {
  padding: 0.34rem 0.62rem;
  border-radius: 999px;
  background: rgba(110, 168, 255, 0.08);
  border: 1px solid rgba(110, 168, 255, 0.16);
  color: var(--text-secondary);
  font-size: 0.74rem;
  white-space: nowrap;
}

.info-grid {
  display: grid;
  gap: 0.7rem;
}

.info-row {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  padding-bottom: 0.7rem;
  border-bottom: 1px solid rgba(155, 174, 201, 0.08);
}

.info-row:last-child {
  padding-bottom: 0;
  border-bottom: 0;
}

.info-label {
  color: var(--text-muted);
  font-size: 0.86rem;
}

.info-value {
  color: var(--text-primary);
  font-size: 0.86rem;
  text-align: right;
  font-weight: 500;
}

.participant-list {
  display: grid;
  gap: 0.75rem;
}

.participant-card {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding: 0.85rem;
  border-radius: var(--radius-lg);
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-color);
  transition:
    transform 0.2s ease,
    border-color 0.2s ease,
    box-shadow 0.2s ease;
}

.participant-card.active {
  border-color: rgba(110, 168, 255, 0.4);
  box-shadow: 0 0 0 1px rgba(110, 168, 255, 0.08), 0 18px 30px rgba(110, 168, 255, 0.08);
}

.participant-card.winner {
  border-color: rgba(93, 228, 207, 0.45);
  box-shadow: 0 0 0 1px rgba(93, 228, 207, 0.08), 0 18px 30px rgba(93, 228, 207, 0.08);
}

.participant-avatar {
  width: 2.6rem;
  height: 2.6rem;
  border-radius: 14px;
  display: grid;
  place-items: center;
  color: white;
  font-weight: 700;
  box-shadow: var(--shadow-sm);
  flex: 0 0 auto;
}

.participant-copy {
  min-width: 0;
  flex: 1;
}

.participant-name-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.participant-name {
  font-size: 0.92rem;
  font-weight: 600;
}

.participant-role {
  font-size: 0.74rem;
  color: var(--text-secondary);
  padding: 0.2rem 0.45rem;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.04);
}

.participant-status {
  display: block;
  margin-top: 0.3rem;
  color: var(--text-secondary);
  font-size: 0.82rem;
}

.activity-list {
  display: grid;
  gap: 0.8rem;
}

.activity-item {
  padding: 0.85rem;
  border-radius: var(--radius-lg);
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid var(--border-color);
}

.activity-topline {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.7rem;
}

.activity-title {
  font-size: 0.9rem;
  font-weight: 600;
}

.activity-time {
  color: var(--text-muted);
  font-size: 0.74rem;
  white-space: nowrap;
}

.activity-detail {
  margin: 0.45rem 0 0;
  color: var(--text-secondary);
  font-size: 0.84rem;
  line-height: 1.6;
}

.design-list {
  margin: 0;
  padding-left: 1.15rem;
  display: grid;
  gap: 0.7rem;
  color: var(--text-secondary);
  line-height: 1.7;
}

.stage {
  min-width: 0;
  display: flex;
  align-items: stretch;
}

@media (max-width: 1280px) {
  .workspace {
    grid-template-columns: 260px minmax(0, 1fr);
  }

  .rail-right {
    grid-column: 1 / -1;
    position: static;
  }
}

@media (max-width: 980px) {
  .hero {
    flex-direction: column;
    align-items: stretch;
  }

  .hero-metrics {
    min-width: 0;
  }

  .workspace {
    grid-template-columns: 1fr;
  }

  .rail-left,
  .rail-right {
    position: static;
  }

  .stage {
    min-height: 0;
  }
}

@media (max-width: 720px) {
  .dashboard {
    padding: 0.85rem;
  }

  .topbar,
  .hero,
  .panel {
    border-radius: 18px;
  }

  .topbar {
    flex-direction: column;
    align-items: stretch;
  }

  .topbar-right {
    justify-content: space-between;
  }

  .game-tabs {
    width: 100%;
    justify-content: space-between;
  }

  .game-tab {
    flex: 1;
  }

  .hero-metrics {
    grid-template-columns: 1fr;
  }
}
</style>
