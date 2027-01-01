(function () {
  const loaderKey = Symbol.for('coronatio.face-stage.loader.v1');
  if (globalThis[loaderKey]) return;
  globalThis[loaderKey] = true;

  function stageRoot() {
    return document.querySelector('[data-stage-root]');
  }

  function setStageMessage(message, state) {
    const root = stageRoot();
    const result = root?.querySelector('[data-stage-vault-result]');
    if (!result) return;
    result.textContent = message;
    if (state) result.dataset.state = state;
  }

  function unlockSucceeded(result) {
    if (!result || typeof result !== 'object') return false;
    const positive = result.ok === true || result.success === true;
    const negative = result.ok === false || result.success === false || result.converged === false
      || result.rolledBack === true || (typeof result.failure === 'string' && result.failure.length > 0);
    return positive && !negative;
  }

  function unlockMessage(result) {
    const rawSignal = result != null && Object.hasOwn(result, 'first_missing_signal')
      ? result.first_missing_signal : result?.firstMissingSignal;
    const signal = rawSignal === 'none' ? null : rawSignal;
    const detail = [result?.failure, result?.error, signal, result?.message]
      .find(value => typeof value === 'string' && value.length > 0);
    return detail ? `Vault unlock failed: ${detail}` : 'Vault unlock failed.';
  }

  function loadFaceTheme(path) {
    if (window.CrownTheme) return Promise.resolve();
    return new Promise((resolve, reject) => {
      const script = document.createElement('script');
      script.src = path;
      script.async = false;
      script.dataset.crownTheme = 'stage-loader';
      script.onload = resolve;
      script.onerror = () => reject(new Error('face-theme-unavailable'));
      document.head.appendChild(script);
    });
  }

  function loadFaceChrome(path) {
    if (typeof window.initializeCoronatioFace === 'function') {
      window.initializeCoronatioFace();
      return Promise.resolve();
    }
    return new Promise((resolve, reject) => {
      const script = document.createElement('script');
      script.src = path;
      script.async = false;
      script.dataset.crownChrome = 'stage-loader';
      script.onload = () => {
        if (typeof window.initializeCoronatioFace !== 'function') {
          reject(new Error('face-initializer-unavailable'));
          return;
        }
        window.initializeCoronatioFace();
        resolve();
      };
      script.onerror = () => reject(new Error('face-chrome-unavailable'));
      document.head.appendChild(script);
    });
  }

  async function fetchAndInsertFace() {
    const root = stageRoot();
    if (!root) return;
    const response = await fetch('/stage', { cache: 'no-store' });
    if (!response.ok) throw new Error(`face-fragment-http-${response.status}`);
    const markup = await response.text();
    if (markup.includes('data-face-stage="vault"')) {
      setStageMessage('Vault remains locked. Verify its status and try again.', 'error');
      return;
    }
    const themePath = response.headers.get('x-coronatio-crown-theme');
    const chromePath = response.headers.get('x-coronatio-crown-chrome');
    if (!themePath || !chromePath) {
      const missing = !themePath ? 'x-coronatio-crown-theme' : 'x-coronatio-crown-chrome';
      setStageMessage(`Could not open Coronatio: missing ${missing} header.`, 'error');
      return;
    }
    root.innerHTML = markup;
    window.htmx.process(root);
    await loadFaceTheme(themePath);
    await loadFaceChrome(chromePath);
  }

  document.addEventListener('input', event => {
    const input = event.target instanceof Element ? event.target.closest('[data-stage-vault-password]') : null;
    if (!input) return;
    const form = input.closest('[data-stage-vault-form]');
    const password = form?.querySelector('[data-stage-vault-password]');
    const submit = form?.querySelector('[data-stage-vault-submit]');
    if (!submit) return;
    submit.disabled = !password?.value || form.dataset.inFlight === 'true';
  });

  document.addEventListener('submit', async event => {
    const form = event.target instanceof Element ? event.target.closest('[data-stage-vault-form]') : null;
    if (!form) return;
    event.preventDefault();
    if (form.dataset.inFlight === 'true') return;
    const root = stageRoot();
    const password = form.querySelector('[data-stage-vault-password]');
    const submit = form.querySelector('[data-stage-vault-submit]');
    if (!root || !password || !submit || !password.value) return;

    const payload = { password: password.value };
    const requestBody = JSON.stringify(payload);
    password.value = '';
    form.dataset.inFlight = 'true';
    submit.disabled = true;
    setStageMessage('Unlocking vault…', 'pending');
    try {
      const response = await fetch('/api/v1/storage/vault/unlock', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        cache: 'no-store',
        body: requestBody
      });
      const result = await response.json().catch(() => null);
      if (!response.ok || !unlockSucceeded(result)) {
        setStageMessage(unlockMessage(result), 'error');
        return;
      }
      setStageMessage('Vault unlocked. Opening Coronatio…', 'success');
      await fetchAndInsertFace();
    } catch (_) {
      setStageMessage('Vault unlock could not be completed.', 'error');
    } finally {
      password.value = '';
      form.dataset.inFlight = 'false';
      if (submit.isConnected) submit.disabled = true;
    }
  });
})();