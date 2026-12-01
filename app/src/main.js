import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';

const target = document.getElementById('app');
if (!target) throw new Error("Élément #app introuvable dans index.html");

mount(App, { target });