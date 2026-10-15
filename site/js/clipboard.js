/** Copy exact code text; report denied/unavailable clipboard access accessibly. */
export function setupClipboard() {
  const status = document.querySelector('#copy-status');
  document.querySelectorAll('[data-copy]').forEach((button) => {
    const label = button.textContent;
    let reset;
    button.hidden = false;
    button.addEventListener('click', async () => {
      clearTimeout(reset);
      button.disabled = true;
      try {
        await navigator.clipboard.writeText(document.getElementById(button.dataset.copy).textContent);
        button.textContent = 'Copied!';
        status.textContent = 'Code copied to clipboard.';
      } catch {
        button.textContent = 'Select code to copy';
        status.textContent = 'Clipboard unavailable. Select the code and copy it manually.';
      } finally {
        button.disabled = false;
        reset = setTimeout(() => { button.textContent = label; }, 2200);
      }
    });
  });
}