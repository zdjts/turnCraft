use axum::response::Html;

pub async fn health() -> &'static str {
    "ok"
}

pub async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

const INDEX_HTML: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Backend Server Test UI</title>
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
</head>
<body>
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
        <input id="roomId" placeholder="demo1" value="demo1" />

        <div class="row">
          <div>
            <label for="maxRound">max_round</label>
            <input id="maxRound" type="number" min="1" value="12" />
          </div>
          <div>
            <label for="firstSide">first_side</label>
            <select id="firstSide">
              <option value="pro" selected>pro</option>
              <option value="con">con</option>
              <option value="judge">judge</option>
            </select>
          </div>
        </div>

        <button id="createRoomBtn">创建房间</button>
        <div id="createRoomStatus" class="status">尚未创建房间</div>

        <p class="small">
          创建成功后，右侧输入 actor_id 并连接 WebSocket。
        </p>
      </div>

      <div class="card">
        <h2>2. 连接与发送消息</h2>

        <label for="actorId">actor_id</label>
        <input id="actorId" placeholder="human1" value="human1" />

        <div class="actions">
          <button id="connectBtn">连接 WebSocket</button>
          <button id="disconnectBtn" class="secondary">断开</button>
        </div>

        <label for="messageInput">发送消息</label>
        <textarea id="messageInput" placeholder="在这里输入人类首条消息..."></textarea>

        <button id="sendBtn">发送</button>

        <div id="wsStatus" class="status">WebSocket 尚未连接</div>
      </div>
    </div>

    <div class="card" style="margin-top: 16px;">
      <h2>3. 日志输出</h2>
      <div id="log" class="log"></div>
    </div>
  </div>

  <script>
    const roomIdEl = document.getElementById('roomId');
    const maxRoundEl = document.getElementById('maxRound');
    const firstSideEl = document.getElementById('firstSide');
    const actorIdEl = document.getElementById('actorId');
    const messageInputEl = document.getElementById('messageInput');
    const createRoomBtn = document.getElementById('createRoomBtn');
    const connectBtn = document.getElementById('connectBtn');
    const disconnectBtn = document.getElementById('disconnectBtn');
    const sendBtn = document.getElementById('sendBtn');
    const createRoomStatusEl = document.getElementById('createRoomStatus');
    const wsStatusEl = document.getElementById('wsStatus');
    const logEl = document.getElementById('log');

    let ws = null;

    function log(line) {
      const time = new Date().toLocaleTimeString();
      logEl.textContent += `[${time}] ${line}\n`;
      logEl.scrollTop = logEl.scrollHeight;
    }

    function setCreateStatus(text) {
      createRoomStatusEl.textContent = text;
    }

    function setWsStatus(text) {
      wsStatusEl.textContent = text;
    }

    function currentWsUrl(roomId, actorId) {
      const scheme = location.protocol === 'https:' ? 'wss:' : 'ws:';
      return `${scheme}//${location.host}/ws/${encodeURIComponent(roomId)}/${encodeURIComponent(actorId)}`;
    }

    async function createRoom() {
      const roomId = roomIdEl.value.trim();
      const maxRound = Number(maxRoundEl.value || 12);
      const firstSide = firstSideEl.value;

      if (!roomId) {
        setCreateStatus('room_id 不能为空');
        return;
      }

      setCreateStatus('正在创建房间...');
      log(`POST /rooms => room_id=${roomId}, max_round=${maxRound}, first_side=${firstSide}`);

      const resp = await fetch('/rooms', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          room_id: roomId,
          max_round: maxRound,
          first_side: firstSide,
        }),
      });

      const text = await resp.text();

      if (!resp.ok) {
        setCreateStatus(`创建失败: ${resp.status}\n${text}`);
        log(`创建失败: ${resp.status} ${text}`);
        return;
      }

      setCreateStatus(`创建成功: ${text}`);
      log(`创建成功: ${text}`);

      try {
        const data = JSON.parse(text);
        if (data.ws_path) {
          log(`WS 路径: ${data.ws_path}`);
        }
      } catch (_) {
        // ignore
      }
    }

    function connectWs() {
      const roomId = roomIdEl.value.trim();
      const actorId = actorIdEl.value.trim();

      if (!roomId) {
        setWsStatus('room_id 不能为空');
        return;
      }

      if (!actorId) {
        setWsStatus('actor_id 不能为空');
        return;
      }

      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.close();
      }

      const url = currentWsUrl(roomId, actorId);
      setWsStatus(`正在连接: ${url}`);
      log(`连接 WebSocket: ${url}`);

      ws = new WebSocket(url);

      ws.onopen = () => {
        setWsStatus(`已连接: ${url}`);
        log('WebSocket 已连接');
      };

      ws.onmessage = (event) => {
        log(`server => ${event.data}`);
      };

      ws.onerror = () => {
        setWsStatus('WebSocket 出错');
        log('WebSocket 出错');
      };

      ws.onclose = () => {
        setWsStatus('WebSocket 已断开');
        log('WebSocket 已断开');
      };
    }

    function disconnectWs() {
      if (ws) {
        ws.close();
        ws = null;
      }
      setWsStatus('WebSocket 已主动断开');
      log('主动断开 WebSocket');
    }

    function sendMessage() {
      const text = messageInputEl.value.trim();

      if (!text) {
        log('消息不能为空');
        return;
      }

      if (!ws || ws.readyState !== WebSocket.OPEN) {
        log('WebSocket 未连接');
        return;
      }

      ws.send(text);
      log(`me => ${text}`);
      messageInputEl.value = '';
    }

    createRoomBtn.addEventListener('click', () => {
      createRoom().catch((err) => {
        setCreateStatus(`创建房间异常: ${err}`);
        log(`创建房间异常: ${err}`);
      });
    });

    connectBtn.addEventListener('click', connectWs);
    disconnectBtn.addEventListener('click', disconnectWs);
    sendBtn.addEventListener('click', sendMessage);

    messageInputEl.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
        sendMessage();
      }
    });

    log('页面已加载，可以先创建房间，再连接 WebSocket。');
  </script>
</body>
</html>"#;
