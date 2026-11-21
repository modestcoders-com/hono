import './style/css/photon.css'
import './style/css/styles.css'

import { createApp } from 'vue'
import App from './App.vue'
import { initTheme } from './services/theme.js'

// Theme vor dem ersten Rendern setzen, damit nichts aufblitzt.
initTheme()

createApp(App).mount('#app')
