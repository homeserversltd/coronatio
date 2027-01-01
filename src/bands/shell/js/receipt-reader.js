(() => {
  function receiptSignal(body) {
    const value = body?.first_missing_signal;
    return typeof value === 'string' && value.trim() ? value : '';
  }

  document.currentScript.coronatioFactories.receiptReader = { receiptSignal };
})();
