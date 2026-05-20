<template>
  <div class="game-container">
    <component :is="gameComponent" :game-state="gameState" @action="emit('action', $event)" />
  </div>
</template>

<script setup>
import { computed } from 'vue'
import TicTacToeBoard from './games/TicTacToeBoard.vue'
import DebatePanel from './games/DebatePanel.vue'

const props = defineProps({
  gameType: {
    type: String,
    required: true,
  },
  gameState: {
    type: Object,
    default: () => ({}),
  },
})

const emit = defineEmits(['action'])

const gameComponents = {
  tictactoe: TicTacToeBoard,
  debate: DebatePanel,
}

const gameComponent = computed(() => {
  return gameComponents[props.gameType] || TicTacToeBoard
})
</script>

<style scoped>
.game-container {
  width: 100%;
  max-width: 800px;
  aspect-ratio: 1;
  display: flex;
  align-items: center;
  justify-content: center;
}
</style>
