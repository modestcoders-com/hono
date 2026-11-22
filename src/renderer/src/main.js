import './style/css/photon.css'
import './style/css/styles.css'

import { createApp } from 'vue'
import App from './App.vue'
import { initTheme } from './services/theme.js'
import { initLocale } from './i18n/index.js'

// Theme und Sprache vor dem ersten Rendern setzen, damit nichts aufblitzt.
initTheme()
initLocale()

createApp(App).mount('#app')
