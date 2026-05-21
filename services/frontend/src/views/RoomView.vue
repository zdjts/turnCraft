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
import { ref, computed, onMounted } from 'vue'
import { useRoute, RouterLink } from 'vue-router'
import { useWebSocket } from '@/composables/useWebSocket'
import TicTacToe from '@/components/TicTacToe.vue'
import Debate from '@/components/Debate.vue'
import type {
  Ws