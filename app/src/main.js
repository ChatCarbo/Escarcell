import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { initialiserTheme } from './lib/theme.svelte.js';

// Thème appliqué avant le premier affichage : pas d'éclair blanc en thème sombre.
initialiserTheme();

const target = document.getElementById('app');
if (!target) throw new Error("Élément #app introuvable dans index.html");

mount(App, { target });