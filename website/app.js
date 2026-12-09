(() => {
  const html = document.documentElement;
  const btnTema = document.getElementById('btn-tema');
  btnTema?.addEventListener('click', () => {
    const actual = html.getAttribute('data-tema') || 'claro';
    html.setAttribute('data-tema', actual === 'claro' ? 'oscuro' : 'claro');
  });

  const filtro = document.getElementById('filtro-manuales');
  const manuales = Array.from(document.querySelectorAll('.manual-item'));
  filtro?.addEventListener('input', (e) => {
    const q = e.target.value.trim().toLowerCase();
    manuales.forEach((card) => {
      const texto = `${card.textContent} ${card.getAttribute('data-keywords') || ''}`.toLowerCase();
      card.style.display = !q || texto.includes(q) ? '' : 'none';
    });
  });

  const modal = document.getElementById('modal-video');
  const modalTitulo = document.getElementById('modal-video-titulo');
  const cerrarModal = document.getElementById('cerrar-modal');
  document.querySelectorAll('.play-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      if (modalTitulo) modalTitulo.textContent = btn.getAttribute('data-video') || 'Video demostrativo';
      if (modal) modal.hidden = false;
    });
  });
  cerrarModal?.addEventListener('click', () => {
    if (modal) modal.hidden = true;
  });

  const formSoporte = document.getElementById('form-soporte');
  const feedback = document.getElementById('soporte-feedback');
  formSoporte?.addEventListener('submit', (e) => {
    e.preventDefault();
    if (feedback) {
      feedback.textContent = 'Consulta registrada. Nuestro equipo te responderá a la brevedad.';
    }
    formSoporte.reset();
  });
})();
