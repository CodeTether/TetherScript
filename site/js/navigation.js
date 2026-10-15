/** Enhance the small-screen navigation, preserving a visible no-JavaScript menu. */
export function setupNavigation() {
  const button = document.querySelector('.menu-toggle');
  const navigation = document.querySelector('#navigation');
  const mobile = window.matchMedia('(max-width: 760px)');
  const close = () => {
    navigation.dataset.collapsed = 'true';
    button.setAttribute('aria-expanded', 'false');
  };
  close();
  button.hidden = false;
  button.addEventListener('click', () => {
    const expanded = button.getAttribute('aria-expanded') !== 'true';
    button.setAttribute('aria-expanded', String(expanded));
    navigation.dataset.collapsed = String(!expanded);
  });
  navigation.addEventListener('click', (event) => {
    if (mobile.matches && event.target.closest('a')) close();
  });
  document.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || !mobile.matches || button.getAttribute('aria-expanded') !== 'true') return;
    close(); button.focus();
  });
}