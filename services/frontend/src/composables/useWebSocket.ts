import { ref, onUnmounted } from 'vue'
import type { WsMessage } from '@/types'

type MessageHandler = (msg: WsMessage) => void

export function useWebSocket(roomId: string, actorId: string) {
  const connected = ref(false)
  const error = ref<string | null>(null)

  let ws: WebSocket | null = null
  const handlers: MessageHandler[] = []

  function connect() {
    const protocol = location.protocol === 'https:' ? 'wss' : 'ws'
    const url = `${protocol}://${location.host}/ws/${roomId}?actor_id=${encodeURIComponent(actorId)}`

    ws = new WebSocket(url)

    ws.onopen = () => {
      connected.value = true
      error.value = null
    }

    ws.onclose = () => {
      connected.value = false
    }

    ws.onerror = () => {
      error.value = 'WebSocket 连接出错'
      connected.value = false
    }

    ws.onmessage = (event: MessageEvent) => {
      try {
        const msg = JSON.parse(event.data as string) as WsMessage
        handlers.forEach((h) => h(msg))
      } catch {
        console.error('Failed to parse WS message', event.data)
      }
    }
  }

  function send(payload: unknown) {
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify(payload))
    }
  }

  function onMessage(handler: MessageHandler) {
    handlers.push(handler)
  }

  function disconnect() {
    ws?.close()
    ws = null
  }

  onUnmounted(disconnect)

  return { connected, error, connect, send, onMessage, disconnect }
}
