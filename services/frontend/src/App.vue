<template>
  <div class="app-layout">
    <header class="app-header">
      <nav>
        <RouterLink to="/" class="logo">🎮 对战平台</RouterLink>
      </nav>
    </header>
    <main class="app-main">
      <RouterView />
    </main>
  </div>
</template>

<script setup lang="ts">
import { RouterLink, RouterView } from 'vue-router'
</script>
