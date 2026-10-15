import { examples } from './example-data.js';

/** Load downloadable sources as text, retaining the last good example on errors. */
export function setupExamples() {
  const buttons = [...document.querySelectorAll('[data-example]')];
  const error = document.querySelector('#example-error');
  const status = document.querySelector('#example-status');
  let request = 0;
  document.querySelector('.example-tabs').hidden = false;
  buttons.forEach((button) => {
    button.setAttribute('aria-pressed', String(button.classList.contains('active')));
    button.addEventListener('click', async () => {
      const current = ++request;
      const name = button.dataset.example;
      const url = `examples/${name}.tether`;
      error.hidden = true;
      try {
        const response = await fetch(url);
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        const source = await response.text();
        if (current !== request) return;
        document.querySelector('#example-code').textContent = source.trimEnd();
        document.querySelector('#example-description').textContent = examples[name].description;
        document.querySelector('#example-output').textContent = examples[name].output;
        document.querySelector('#example-filename').textContent = `${name}.tether`;
        document.querySelector('#example-download').setAttribute('href', url);
        buttons.forEach((other) => {
          const active = other === button;
          other.classList.toggle('active', active);
          other.setAttribute('aria-pressed', String(active));
        });
        status.textContent = `Showing ${name}.tether.`;
      } catch {
        if (current !== request) return;
        const link = document.createElement('a');
        link.href = url;
        link.textContent = `Download ${name}.tether`;
        error.replaceChildren(`Could not load ${name}.tether. Try again, or `, link, '.');
        error.hidden = false;
      }
    });
  });
}