'use strict';
const grid = document.getElementById('grid');
const statusLabel = document.getElementById('status');
const velocity = document.getElementById('velocity');
const actionError = document.getElementById('action-error');
const pads = [];
const previous = [];

velocity.addEventListener('input', () => {
  document.getElementById('velocity-display').value = velocity.value;
});

async function tap(number) {
  try {
    const response = await fetch(`/api/v1/pads/${number}/tap/${velocity.value}`, {method: 'POST'});
    if (!response.ok) throw Error();
    actionError.textContent = '';
  } catch {
    actionError.textContent = 'The runtime could not confirm this tap.';
  }
}

function buildGrid(width, height) {
  grid.replaceChildren();
  pads.length = previous.length = 0;
  for (let row = 0; row < height; row++) {
    for (let column = 0; column < width; column++) {
      const number = (height - 1 - row) * width + column;
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'pad';
      button.setAttribute('aria-label', `Pad ${number}, row ${row + 1}, column ${column + 1}`);
      const label = document.createElement('span');
      label.textContent = String(number).padStart(2, '0');
      button.append(label);
      button.addEventListener('click', () => tap(number));
      pads.push(button);
      grid.append(button);
    }
  }
}

async function refresh() {
  let interval = 50;
  try {
    const response = await fetch('/api/v1/state', {cache: 'no-store'});
    if (!response.ok) throw Error();
    const state = await response.json();
    if (pads.length !== state.pixels.length) buildGrid(state.width, state.height);
    for (let i = 0; i < pads.length; i++) {
      const color = state.pixels[i];
      if (previous[i] !== color) {
        if (color === '#000000') pads[i].style.removeProperty('--led');
        else pads[i].style.setProperty('--led', color);
        previous[i] = color;
      }
      if (pads[i].disabled) pads[i].disabled = false;
    }
    document.getElementById('hits').textContent = state.hits;
    document.getElementById('held').textContent = state.held_notes;
    statusLabel.textContent = 'Connected';
    statusLabel.classList.add('online');
  } catch {
    statusLabel.textContent = 'Reconnecting';
    statusLabel.classList.remove('online');
    pads.forEach(button => { button.disabled = true; });
    interval = 1000;
  }
  window.setTimeout(refresh, interval);
}

refresh();
