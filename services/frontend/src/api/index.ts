import type {
  CreateRoomRequest,
  CreateRoomResponse,
  RoomInfo
} from '@/types'

const BASE = '/api'

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE}${path}`, {
    headers: { 'Content-Type': 'application/json' },
    ...init
  })
  if (!res.ok) {
    const text = await res.text()
    throw new Error(text || `HTTP ${res.status}`)
  }
  return res.json() as Promise<T>
}

export const api = {
  createRoom(body: CreateRoomRequest): Promise<CreateRoomResponse> {
    return request('/rooms', {
      method: 'POST',
      body: JSON.stringify(body)
    })
  },

  listRooms(): Promise<RoomInfo[]> {
    return request('/rooms')
  },

  getRoom(roomId: string): Promise<RoomInfo> {
    return request(`/rooms/${roomId}`)
  }
}
