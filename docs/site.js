const menu = document.querySelector('.menu');
menu.hidden = false;
menu.addEventListener('click', () => {
  const opening = menu.getAttribute('aria-expanded') !== 'true';
  menu.setAttribute('aria-expanded', opening);
  if (opening) document.querySelector('#navigation a').focus();
});
document.querySelector('nav').addEventListener('click', () => menu.setAttribute('aria-expanded', 'false'));
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && menu.getAttribute('aria-expanded') === 'true') {
    menu.setAttribute('aria-expanded', 'false');
    menu.focus();
  }
});

// The preview link still opens the journal screenshot without JavaScript.
const preview = document.querySelector('dialog');
if (preview.showModal) {
  const views = preview.querySelectorAll('button[aria-controls]');
  const show = active => {
    for (const button of views) {
      button.setAttribute('aria-pressed', button === active);
      document.getElementById(button.getAttribute('aria-controls')).hidden = button !== active;
    }
  };
  for (const button of views) button.addEventListener('click', () => show(button));
  document.getElementById('preview').addEventListener('click', event => {
    event.preventDefault();
    show(views[0]);
    preview.showModal();
  });
  preview.addEventListener('click', event => {
    if (event.target === preview) preview.close();
  });
}

for (const panel of document.querySelectorAll('.console')) {
  const code = panel.querySelector('code');
  const button = document.createElement('button');
  button.innerHTML = '<svg aria-hidden="true"><use href="#copy"/></svg><span aria-live="polite">Copy</span>';
  const label = button.querySelector('span');
  panel.querySelector('.console-bar').append(button);
  let reset;
  button.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(code.textContent);
      label.textContent = 'Copied!';
    } catch {
      window.getSelection().selectAllChildren(code);
      label.textContent = 'Selected';
    }
    clearTimeout(reset);
    reset = setTimeout(() => { label.textContent = 'Copy'; }, 2000);
  });
}
