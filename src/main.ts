import { mount } from 'svelte';
import '@fontsource-variable/inter';
import '@fontsource-variable/newsreader';
import './style.css';
import App from './App.svelte';
mount(App, { target: document.getElementById('app')! });
