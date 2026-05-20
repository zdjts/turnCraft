<template>
  <div class="app-shell">
    <Dashboard />
  </div>
</template>

<script setup>
import Dashboard from './components/Dashboard.vue'
</script>

<style>
:root {
  --bg-page: #07111f;
  --bg-surface: rgba(11, 18, 32, 0.88);
  --bg-panel: rgba(16, 25, 40, 0.88);
  --bg-panel-strong: rgba(21, 32, 50, 0.96);
  --bg-elevated: rgba(27, 39, 60, 0.98);

  --border-color: rgba(155, 174, 201, 0.14);
  --border-strong: rgba(155, 174, 201, 0.22);

  --text-primary: #f4f8fc;
  --text-secondary: #a8b8cd;
  --text-muted: #6f819a;

  --accent-blue: #6ea8ff;
  --accent-cyan: #5de4cf;
  --accent-orange: #ffb86b;
  --accent-purple: #b59cff;

  --shadow-lg: 0 28px 60px rgba(0, 0, 0, 0.38);
  --shadow-md: 0 16px 36px rgba(0, 0, 0, 0.28);
  --shadow-sm: 0 10px 22px rgba(0, 0, 0, 0.18);

  --radius-xl: 24px;
  --radius-lg: 18px;
  --radius-md: 14px;
  --radius-sm: 10px;
}

html,
body,
#app {
  min-height: 100%;
}

body {
  margin: 0;
  color: var(--text-primary);
  background:
    radial-gradient(circle at top left, rgba(110, 168, 255, 0.18), transparent 30%),
    radial-gradient(circle at top right, rgba(93, 228, 207, 0.12), transparent 26%),
    linear-gradient(135deg, #07111f 0%, #0b1627 48%, #060b14 100%);
  font-family:
    Inter,
    "PingFang SC",
    "Hiragino Sans GB",
    "Microsoft YaHei",
    "Noto Sans CJK SC",
    system-ui,
    -apple-system,
    sans-serif;
  overflow-x: hidden;
}

button,
input,
textarea {
  font: inherit;
}

* {
  box-sizing: border-box;
}

::selection {
  background: rgba(110, 168, 255, 0.28);
  color: var(--text-primary);
}

.app-shell {
  min-height: 100vh;
}
</style>
