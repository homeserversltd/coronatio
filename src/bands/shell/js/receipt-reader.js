(() => {
  const receiptField = (body, canonical, legacy) =>
    body != null && Object.hasOwn(body, canonical) ? body[canonical] : body?.[legacy];

  function receiptSignal(body) {
    const value = receiptField(body, 'first_missing_signal', 'firstMissingSignal');
    return typeof value === 'string' && value.trim() && value !== 'none' ? value : '';
  }

  document.currentScript.coronatioFactories.receiptReader = { receiptField, receiptSignal };
})();
