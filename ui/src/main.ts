import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { watchErrors } from '$lib/errors';

watchErrors();
mount(App, { target: document.getElementById('app')! });
