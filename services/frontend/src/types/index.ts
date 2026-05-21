export type GameType = 'tictactoe' | 'lincoln'

export type ActorKind = 'Human' | 'Ai'

export interface Actor {
  id: string
  kind: ActorKind
  role: string
}

// ── REST API shapes ──────────────────────────────────────────────

export interface CreateRoomRequest {
  game_type: GameType
  actor_id: string
  actor_kind: ActorKind
}

export interface CreateRoomResponse {
  room_id: string
}

export interface RoomInfo {
  room_id: string
  game_type: GameType
  actors: Actor[]
}

// ── WebSocket message shapes ─────────────────────────────────────

export type WsMessageKind =
  | 'state'       // full room state update
  | 'action'      // a player action was applied
  | 'join'        // an actor joined
  | 'error'       // server-side error
  | 'over'        // game over

export interface WsMessage<T = unknown> {
  kind: WsMessageKind
  payload: T
}

// ── TicTacToe ────────────────────────────────────────────────────

export type TicTacToeCell = 'X' | 'O' | null

export interface TicTacToeState {
  board: TicTacToeCell[]
  current_actor_id: string
  winner: string | null
}

export interface TicTacToeAction {
  actor_id: string
  position: number // 0-8
}

// ── Lincoln (Debate) ─────────────────────────────────────────────

export interface DebateAction {
  actor_id: string
  content: string
}

export interface DebateState {
  topic: string
  history: DebateAction[]
  current_actor_id: string
  round: number
  max_rounds: number
}
