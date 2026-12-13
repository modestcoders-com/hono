<script setup>
import { onMounted, onUnmounted, ref } from 'vue'
import Main from './components/Main.vue'
import Footers from './components/Footers.vue'
import { init, openView, refreshNow, session } from './stores/session.js'
import { t } from './i18n/index.js'
import { invoke, isDesktop } from './services/api.js'

const maximized = ref(false)
const menuOpen = ref(false)
let appWindow = null
let unlistenResize = null

onMounted(async () => {
  init()
  document.addEventListener('click', closeMenu)
  if (!isDesktop) return

  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  appWindow = getCurrentWindow()
  maximized.value = await appWindow.isMaximized()
  unlistenResize = await appWindow.onResized(async () => {
    maximized.value = await appWindow.isMaximized()
  })
})

onUnmounted(() => {
  document.removeEventListener('click', closeMenu)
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

function toggleMenu() {
  menuOpen.value = !menuOpen.value
}

function closeMenu() {
  menuOpen.value = false
}

async function doRefresh() {
  closeMenu()
  await refreshNow()
}

function doSettings() {
  closeMenu()
  openView('settings')
}

async function doQuit() {
  closeMenu()
  if (isDesktop) await invoke('app_quit')
}
</script>

<template>
  <div class="app-container" :class="{ 'is-disconnected': !session.connection.connected }">
    <header class="titlebar" @dblclick="toggleMaximize" data-tauri-drag-region>
      <div class="appabout">
        <div class="hamburgermenu" @click.stop="toggleMenu()">☰</div>
        <div class="title">hono</div>
        <div v-if="menuOpen" class="hono-menu" @click.stop>
          <button class="hono-menu-item" @click="doRefresh">
            <span class="icon icon-arrows-ccw" /> {{ t('menu.refresh') }}
          </button>
          <button class="hono-menu-item" @click="doSettings">
            <span class="icon icon-cog" /> {{ t('menu.settings') }}
          </button>
          <button class="hono-menu-item" @click="doQuit">
            <span class="icon icon-logout" /> {{ t('menu.quit') }}
          </button>
        </div>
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
