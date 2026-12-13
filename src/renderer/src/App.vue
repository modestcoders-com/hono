<script setup>
import { onMounted, onUnmounted, ref } from 'vue'
import Main from './components/Main.vue'
import Footers from './components/Footers.vue'
import { init, session } from './stores/session.js'
import { isDesktop } from './services/api.js'

const maximized = ref(false)
let appWindow = null
let unlistenResize = null

onMounted(async () => {
  init()
  if (!isDesktop) return

  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  appWindow = getCurrentWindow()
  maximized.value = await appWindow.isMaximized()
  unlistenResize = await appWindow.onResized(async () => {
    maximized.value = await appWindow.isMaximized()
  })
})

onUnmounted(() => {
  if (unlistenResize) unlistenResize()
})

// Minimieren und Schließen legen die App ins Tray. Beendet wird über das
// Tray-Menü; dort steht „Beenden".
async function minimize() {
  if (appWindow) await appWindow.hide()
}

async function toggleMaximize() {
  if (appWindow) await appWindow.toggleMaximize()
}

async function closeApp() {
  if (appWindow) await appWindow.hide()
}

async function showpopupmenu() {
  alert("working!")
}
</script>

<template>
  <div class="app-container" :class="{ 'is-disconnected': !session.connection.connected }">
    <header class="titlebar" @dblclick="toggleMaximize" data-tauri-drag-region>
      <div class="appabout">
        <div class="hamburgermenu" @click.stop="showpopupmenu()">☰</div>
        <div class="title">hono</div>
      </div>
      <div class="window-controls float-right">
        <button class="window-dot dot-min" title="Ins Tray" @click.stop="minimize()" />
        <button
          class="window-dot dot-max"
          :title="maximized ? 'Wiederherstellen' : 'Maximieren'"
          @click.stop="toggleMaximize"
        />
        <button class="window-dot dot-close" title="Ins Tray" @click.stop="closeApp()" />
      </div>
    </header>
    <Main />
    <Footers />
  </div>
</template>
