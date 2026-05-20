<template>
  <div class="wrap">
    <h1>Backend Server Test UI</h1>
    <p class="muted">
      用于测试：HTTP 创建房间、WebSocket 连接、人类首发消息、AI 自动回复。
      页面和后端同源访问时最方便。
    </p>

    <div class="grid">
      <div class="card">
        <h2>1. 创建房间</h2>

        <label for="roomId">room_id</label>
        <input id="roomId" v-model="roomId" placeholder="demo1" value="demo1" />

        <div class="row">
          <div>
            <label for="maxRound">max_round</label>
            <input id="maxRound" v-model.number="maxRound" type="number" min="1" value="12" />
          </div>
          <div>
            <label for="firstSide">first_side</label>
            <select id="firstSide" v-model="firstSide">
              <option value="pro" selected>pro</option>
              <option value="con">con</option>
              <option value="judge">judge</option>
            </select>
          </div>
        </div>

        <button @click="createRoom">创建房间</button>
        <div class="status">{{ createRoomStatus }}</div>

        <p class="small">
          创建成功后，右侧输入 actor_id 并连接 WebSocket。
        </p>
      </div>

      <div class="card">
        <h2>2. 连接与发送消息</h2>

        <label for="actorId">actor_id</label>
        <input id="actorId" v-model="actorId" placeholder="human1" value="human1" />

        <div class="actions">
          <button @click="connectWs">连接 WebSocket</button>
          <button @click="disconnectWs" class="secondary">断开</button>
        </div>

        <label for="messageInput">发送消息</label>
        <textarea id="messageInput" v-model="messageInput" placeholder="在这里输入人类首条消息..."></textarea>

        <button @click="sendMessage">发送</button>

        <div class="status">{{ wsStatus }}</div>
      </div>
    </div>

    <div class="card" style="margin-top: 16px;">
      <h2>3. 日志输出</h2>
      <div class="log">{{ logs }}</div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'

const roomId = ref('demo1')
const maxRound = ref(12)
const firstSide = ref('pro')
const actorId = ref('human1')
const messageInput = ref('')
const createRoomStatus = ref('尚未创建房间')
const wsStatus = ref('WebSocket 尚未连接')
const logs = ref('')

let ws = null

function log(line) {
  const time = new Date().toLocaleTimeString()
  logs.value += `[${time}] ${line}\n`
}

function currentWsUrl(roomIdVal, actorIdVal) {
  const scheme = location.protocol === 'https:' ? 'wss:' : 'ws:'
  return `${scheme}//${location.host}/ws/${encodeURIComponent(roomIdVal)}/${encodeURIComponent(actorIdVal)}`
}

async function createRoom() {
  const roomIdVal = roomId.value.trim()
  const maxRoundVal = maxRound.value || 12
  const firstSideVal = firstSide.value

  if (!roomIdVal) {
    createRoomStatus.value = 'room_id 不能为空'
    return
  }

  createRoomStatus.value = '正在创建房间...'
  log(`POST /rooms => room_id=${roomIdVal}, max_round=${maxRoundVal}, first_side=${firstSideVal}`)

  const resp = await fetch('/rooms', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      room_id: roomIdVal,
      max_round: maxRoundVal,
      first_side: firstSideVal,
    }),
  })

  const text = await resp.text()

  if (!resp.ok) {
    createRoomStatus.value = `创建失败: ${resp.status}\n${text}`
    log(`创建失败: ${resp.status} ${text}`)
    return
  }

  createRoomStatus.value = `创建成功: ${text}`
  log(`创建成功: ${text}`)

  try {
    const data = JSON.parse(text)
    if (data.ws_path) {
      log(`WS 路径: ${data.ws_path}`)
    }
  } catch (_) {
    // ignore
  }
}

function connectWs() {
  const roomIdVal = roomId.value.trim()
  const actorIdVal = actorId.value.trim()

  if (!roomIdVal) {
    wsStatus.value = 'room_id 不能为空'
    return
  }

  if (!actorIdVal) {
    wsStatus.value = 'actor_id 不能为空'
    return
  }

  if (ws && ws.readyState === WebSocket.OPEN) {
    ws.close()
  }

  const url = currentWsUrl(roomIdVal, actorIdVal)
  wsStatus.value = `正在连接: ${url}`
  log(`连接 WebSocket: ${url}`)

  ws = new WebSocket(url)

  ws.onopen = () => {
    wsStatus.value = `已连接: ${url}`
    log('WebSocket 已连接')
  }

  ws.onmessage = (event) => {
    log(`server => ${event.data}`)
  }

  ws.onerror = () => {
    wsStatus.value = 'WebSocket 出错'
    log('WebSocket 出错')
  }

  ws.onclose = () => {
    wsStatus.value = 'WebSocket 已断开'
    log('WebSocket 已断开')
  }
}

function disconnectWs() {
  if (ws) {
    ws.close()
    ws = null
  }
  wsStatus.value = 'WebSocket 已主动断开'
  log('主动断开 WebSocket')
}

function sendMessage() {
  const text = messageInput.value.trim()

  if (!text) {
    log('消息不能为空')
    return
  }

  if (!ws || ws.readyState !== WebSocket.OPEN) {
    log('WebSocket 未连接')
    return
  }

  ws.send(text)
  log(`me => ${text}`)
  messageInput.value = ''
}

onMounted(() => {
  log('页面已加载，可以先创建房间，再连接 WebSocket。')
})
</script>

<style>
:root {
  color-scheme: light;
}
body {
  margin: 0;
  font-family: ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  background: #f6f7fb;
  color: #1f2937;
}
.wrap {
  max-width: 1100px;
  margin: 0 auto;
  padding: 24px;
}
.grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 16px;
}
.card {
  background: #fff;
  border: 1px solid #e5e7eb;
  border-radius: 12px;
  padding: 16px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.04);
}
h1 {
  margin: 0 0 8px 0;
  font-size: 24px;
}
h2 {
  margin: 0 0 12px 0;
  font-size: 18px;
}
label {
  display: block;
  font-size: 14px;
  margin: 12px 0 6px;
  color: #374151;
}
input, select, textarea, button {
  width: 100%;
  box-sizing: border-box;
  border-radius: 8px;
  border: 1px solid #d1d5db;
  padding: 10px 12px;
  font-size: 14px;
  font: inherit;
  background: #fff;
}
textarea {
  resize: vertical;
  min-height: 120px;
}
button {
  cursor: pointer;
  background: #111827;
  color: #fff;
  border: none;
  margin-top: 12px;
}
button.secondary {
  background: #374151;
}
button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}
.row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.muted {
  color: #6b7280;
  font-size: 13px;
  line-height: 1.5;
}
.status {
  padding: 10px 12px;
  border-radius: 8px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  color: #1d4ed8;
  font-size: 13px;
  margin-top: 12px;
  white-space: pre-wrap;
}
.log {
  min-height: 420px;
  max-height: 420px;
  overflow: auto;
  background: #0f172a;
  color: #e5e7eb;
  border-radius: 12px;
  padding: 12px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 13px;
  line-height: 1.5;
  white-space: pre-wrap;
}
.actions {
  display: flex;
  gap: 8px;
  margin-top: 12px;
}
.actions > button {
  flex: 1;
}
.small {
  font-size: 12px;
  color: #6b7280;
}
</style>
