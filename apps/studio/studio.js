'use strict';

const byId = id => document.getElementById(id);
const grid = byId('grid');
const statusLabel = byId('status');
const velocity = byId('velocity');
const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
const pads = [];
const lastColors = [];
let gridWidth = 0;
let gridHeight = 0;
let selectedIndex = 0;
let lastHitButton = null;
let previousHits = null;
let unlitRgb;

function showText(id, value) {
  const element = byId(id);
  const text = String(value ?? '—');
  if (element.textContent !== text) element.textContent = text;
}

velocity.addEventListener('input', () => {
  byId('velocity-display').value = velocity.value;
});

async function tap(pad) {
  try {
    const response = await fetch(`/api/v1/pads/${pad}/tap/${velocity.value}`, {
      method: 'POST',
      signal: AbortSignal.timeout(3000)
    });
    if (!response.ok) throw Error();
    showText('action-error', '');
  } catch {
    showText('action-error', 'The runtime could not confirm this tap.');
  }
}

function selectPad(index) {
  pads[selectedIndex].tabIndex = -1;
  selectedIndex = index;
  pads[index].tabIndex = 0;
}

function buildGrid(width, height) {
  gridWidth = width;
  gridHeight = height;
  grid.replaceChildren();
  pads.length = lastColors.length = 0;
  lastHitButton = null;
  selectedIndex = (height - 1) * width;
  grid.style.gridTemplateColumns = `repeat(${width}, minmax(0,1fr))`;
  for (let index = 0; index < width * height; index++) {
    const row = Math.floor(index / width);
    const column = index % width;
    const pad = (height - 1 - row) * width + column;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'pad';
    button.tabIndex = index === selectedIndex ? 0 : -1;
    button.setAttribute('aria-label', `Pad ${pad}, row ${row + 1}, column ${column + 1}`);
    button.textContent = String(pad).padStart(2, '0');
    button.addEventListener('focus', () => selectPad(index));
    button.addEventListener('click', () => {
      selectPad(index);
      tap(pad);
    });
    pads.push(button);
    grid.append(button);
  }
  unlitRgb = rgbChannels(getComputedStyle(pads[0]).getPropertyValue('--off').trim());
}

grid.addEventListener('keydown', event => {
  const row = Math.floor(selectedIndex / gridWidth);
  const column = selectedIndex % gridWidth;
  let next = selectedIndex;
  switch (event.key) {
    case 'ArrowLeft': if (column > 0) next--; break;
    case 'ArrowRight': if (column + 1 < gridWidth) next++; break;
    case 'ArrowUp': if (row > 0) next -= gridWidth; break;
    case 'ArrowDown': if (row + 1 < gridHeight) next += gridWidth; break;
    case 'Home': next -= column; break;
    case 'End': next += gridWidth - column - 1; break;
    default:
      if (event.repeat && (event.key === 'Enter' || event.key === ' ')) event.preventDefault();
      return;
  }
  event.preventDefault();
  pads[next].focus();
});

function rgbChannels(hex) {
  return [1, 3, 5].map(offset => Number.parseInt(hex.slice(offset, offset + 2), 16));
}

function labelColor(rgb) {
  const linear = rgb.map(byte => {
    const channel = byte / 255;
    return channel <= .04045 ? channel / 12.92 : ((channel + .055) / 1.055) ** 2.4;
  });
  const luminance = .2126 * linear[0] + .7152 * linear[1] + .0722 * linear[2];
  return luminance > .18 ? '#000' : '#fff';
}

function renderFrame(state) {
  if (gridWidth !== state.width || gridHeight !== state.height) buildGrid(state.width, state.height);
  for (let i = 0; i < pads.length; i++) {
    const color = state.pixels[i];
    if (lastColors[i] !== color) {
      if (color === '#000000') {
        pads[i].style.removeProperty('--led');
        pads[i].style.removeProperty('--pad-ink');
      } else {
        // Screen the runtime's LED color over the graphite surface, so even
        // a dim LED adds light. The engine supplies every frame and its timing.
        const display = rgbChannels(color).map((channel, i) =>
          Math.round(unlitRgb[i] + (255 - unlitRgb[i]) * channel / 255));
        pads[i].style.setProperty('--led', `rgb(${display.join(',')})`);
        pads[i].style.setProperty('--pad-ink', labelColor(display));
      }
      lastColors[i] = color;
    }
    if (pads[i].disabled) pads[i].disabled = false;
  }
}

function renderInspector(state) {
  showText('show-name', state.show_name);
  showText('effect', state.effect.id);
  showText('duration', `· ${state.effect.duration_ms} ms`);
  const swatch = byId('effect-swatch');
  swatch.hidden = false;
  swatch.style.backgroundColor = state.effect.color;
  showText('route', `${state.routing.base_note} / ${state.routing.channel}`);
  showText('hits', state.hits);
  showText('held', state.held_notes);

  const last = state.last_event;
  const isEmpty = !last;
  if (byId('empty-hit').hidden === isEmpty) {
    byId('empty-hit').hidden = !isEmpty;
    byId('last-event').setAttribute('aria-hidden', String(isEmpty));
  }
  if (last && previousHits !== null && state.hits > previousHits) {
    showText('hit-announcement', `Hit ${state.hits}. Pad ${last.pad}, MIDI note ${last.note}, velocity ${last.velocity}, channel ${last.channel}.`);
  }
  previousHits = state.hits;
  showText('last-pad', last?.pad);
  showText('last-note', last?.note);
  showText('last-velocity', last?.velocity);
  showText('last-channel', last?.channel);
  const index = last ? (gridHeight - 1 - Math.floor(last.pad / gridWidth)) * gridWidth + last.pad % gridWidth : -1;
  const marker = pads[index] ?? null;
  if (lastHitButton !== marker) {
    lastHitButton?.classList.remove('last-hit');
    marker?.classList.add('last-hit');
    lastHitButton = marker;
  }
}

async function refresh() {
  let interval = document.hidden ? 500 : reducedMotion.matches ? 150 : 50;
  try {
    const response = await fetch('/api/v1/state', {cache: 'no-store', signal: AbortSignal.timeout(3000)});
    if (!response.ok) throw Error();
    const state = await response.json();
    if (state.mode !== 'simulator' || state.status !== 'running') throw Error();
    renderFrame(state);
    renderInspector(state);
    showText('status', 'Simulator online');
    statusLabel.classList.add('online');
  } catch {
    showText('status', 'Reconnecting');
    statusLabel.classList.remove('online');
    pads.forEach(button => {
      button.disabled = true;
      button.style.removeProperty('--led');
      button.style.removeProperty('--pad-ink');
    });
    lastColors.length = 0;
    showText('held', null);
    interval = 1000;
  }
  window.setTimeout(refresh, interval);
}

refresh();
