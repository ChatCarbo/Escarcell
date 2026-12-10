import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { initialiserTheme } from './lib/theme.svelte.js';

// Thème appliqué avant le premier affichage : pas d'éclair blanc en thème sombre.
initialiserTheme();

// Android (0.8.5) : l'application s'affiche sous la barre d'état et la barre de navigation du système. La classe sert de
// repli quand la WebView ne donne pas les marges de sécurité (env(safe-area-inset-*)).
if (/Android/i.test(navigator.userAgent)) document.documentElement.classList.add('android');

const target = document.getElementById('app');
if (!target) throw new Error("Élément #app introuvable dans index.html");

mount(App, { target });