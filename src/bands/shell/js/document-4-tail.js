    // modal open/close/backdrop clicks handled by the delegated body click listener above (survives HTMX swaps)
    function dismissCoronatioToast(toast) {
      if (!toast || toast.classList.contains('toast-exit')) return;
      window.clearTimeout(Number(toast.dataset.toastTimer || 0));
      toast.classList.add('toast-exit');
    }
    function startCoronatioToastTimer(toast, duration) {
      window.clearTimeout(Number(toast.dataset.toastTimer || 0));
      if (toast.hasAttribute('data-toast-persistent')) return;
      toast.dataset.toastRemaining = String(duration);
      toast.dataset.toastStartedAt = String(Date.now());
      toast.dataset.toastTimer = String(window.setTimeout(() => dismissCoronatioToast(toast), duration));
    }
    // Fragment requests use data-coronatio-toast-request textContent, data-toast-kind,
    // and optional data-toast-timeout-ms inside data-coronatio-toast-stack; chrome stays crown-owned.
    function showCoronatioToast(message, variant = 'info', timeout = 3000) {
      const stack = document.querySelector('[data-coronatio-toast-stack]');
      if (!stack || !message) return;
      const allowed = ['info', 'success', 'warning', 'error'];
      const resolvedVariant = allowed.includes(variant) ? variant : 'info';
      const duration = Number.isInteger(timeout) && timeout >= 1 && timeout <= 2147483647 ? timeout : 3000;
      const persistent = timeout === null;
      const rawMessage = String(message);
      const existing = [...stack.querySelectorAll('[data-coronatio-toast]')].find(toast =>
        !toast.classList.contains('toast-exit') && toast.dataset.toastMessage === rawMessage && toast.dataset.toastVariant === resolvedVariant);
      if (existing) {
        const count = Number(existing.dataset.toastCount || 1) + 1;
        existing.dataset.toastCount = String(count);
        const text = existing.querySelector('.toast-message');
        let extension = text.querySelector('.toast-extension-count');
        if (!extension) {
          extension = document.createElement('span');
          extension.className = 'toast-extension-count';
          text.prepend(extension);
        }
        extension.textContent = `(×${count}) `;
        if (persistent) existing.dataset.toastPersistent = '';
        if (existing.matches(':hover')) {
          window.clearTimeout(Number(existing.dataset.toastTimer || 0));
          delete existing.dataset.toastTimer;
          existing.dataset.toastRemaining = String(duration);
        } else {
          startCoronatioToastTimer(existing, duration);
        }
        return;
      }
      const toast = document.querySelector(`template[data-coronatio-toast-template="${resolvedVariant}"]`)?.content.firstElementChild?.cloneNode(true);
      if (!toast) return;
      toast.dataset.toastMessage = rawMessage;
      toast.dataset.toastVariant = resolvedVariant;
      if (persistent) toast.dataset.toastPersistent = '';
      toast.querySelector('.toast-message').textContent = rawMessage;
      stack.appendChild(toast); startCoronatioToastTimer(toast, duration);
    }
    document.body.addEventListener('htmx:afterSettle', event => {
      document.querySelectorAll('[data-coronatio-toast-stack] [data-coronatio-toast-request]').forEach(request => {
        const message = request.textContent;
        const variant = request.getAttribute('data-toast-kind');
        const timeout = Number(request.getAttribute('data-toast-timeout-ms'));
        request.remove();
        showCoronatioToast(message, variant, timeout);
      });
    });
    function toggleLoadingSpinnerDemo(loadingToggle) {
      const specimen = loadingToggle.closest('[data-loading-spinner-catalog]'); const frame = specimen?.querySelector('[data-loading-spinner-frame]'); const result = specimen?.querySelector('[data-loading-spinner-result]'); if (!frame || !result) return;
      const loading = frame.dataset.loadingSpinnerState !== 'loaded'; frame.dataset.loadingSpinnerState = loading ? 'loaded' : 'loading'; loadingToggle.setAttribute('aria-pressed', String(!loading)); loadingToggle.textContent = loading ? 'Show loading state' : 'Show loaded state'; result.textContent = loading ? 'Loaded state active' : 'Loading state active'; frame.innerHTML = loading ? '<p><strong>Network data ready</strong></p>' : '<div class="network-loading"><div class="loading-spinner medium" role="progressbar" aria-label="Loading network data"></div><p>Loading network data...</p></div>';
    }
    function hydrateThemeTruth() {
      const target = document.querySelector('[data-theme-token-readout]');
      if (!target) return;
      const computed = getComputedStyle(document.documentElement);
      const tokens = [
        ['--primary', 'dark.json primary #323840'],
        ['--primaryHover', 'dark.json primaryHover #6B7280'],
        ['--success', 'dark.json success #10B981'],
        ['--status-up', 'dark.json statusUp #10B981'],
        ['--accent', 'dark.json accent #A78BFA'],
        ['--theme-control-height', 'theme sizing token'],
        ['--theme-font-family', 'theme font token']
      ];
      target.innerHTML = tokens.map(([token, source]) => `<tr><td>${token}</td><td>${computed.getPropertyValue(token).trim()}</td><td>${source}</td></tr>`).join('');
    }
    function hydrateThemeTokenLab() {
      const root = document.documentElement;
      document.querySelectorAll('[data-theme-token-slider]').forEach(slider => {
        const themeProperty = slider.dataset.themeTokenSlider;
        const row = slider.closest('[data-theme-token-control]');
        const unit = row?.dataset.themeTokenUnit || '';
        const output = document.querySelector(`[data-theme-token-output="${themeProperty}"]`);
        const apply = () => {
          const value = `${slider.value}${unit}`;
          root.style.setProperty(themeProperty, value);
          if (output) output.textContent = value;
          row?.setAttribute('data-theme-token-current', value);
        };
        slider.addEventListener('input', apply);
        apply();
      });
    }
    __EXPLAIN_CLIENT__
__CHOICE_CLIENT__
__FOLDER_PICKER_CLIENT__
__SCHEDULE_MODAL_CLIENT__
__TABLE_SORT_CLIENT__
__MODAL_DISMISS_CLIENT__
    hydrateFavoriteManifest(); hydrateThemeTruth(); hydrateThemeTokenLab();
    hydrateUptime();
    setInterval(tickUptime, 1000);

  