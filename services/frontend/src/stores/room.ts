import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api } from '@/api'
import type { RoomInfo, CreateRoomRequest } from '@/types'

export const useRoomStore = defineStore('room', () => {
  const rooms = ref<RoomInfo[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)

  async function fetchRooms() {
    loading.value = true
    error.value = null
    try {
      rooms.value = await api.listRooms()
    } catch (e) {
      error.value = (e as Error).message
    } finally {
      loading.value = false
    }
  }

  async function createRoom(req: CreateRoomRequest): Promise<string | null> {
    loading.value = true
    error.value = null
    try {
      const res = await api.createRoom(req)
      return res.room_id
    } catch (e) {
      error.value = (e as Error).message
      return null
    } finally {
      loading.value = false
    }
  }

  return { rooms, loading, error, fetchRooms, createRoom }
})
