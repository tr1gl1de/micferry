import { mount } from 'svelte';
import './app.css';
import Mockup from './Mockup.svelte';

mount(Mockup, { target: document.getElementById('app')! });
