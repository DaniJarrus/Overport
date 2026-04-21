import { invoke } from '@tauri-apps/api/core';
import './styles.css';

interface PortProcess {
  port: number;
  pid: string;
  name: string;
  is_favorite: boolean;
}

let allPorts: PortProcess[] = [];

// 1. ESCUCHADOR GLOBAL PARA LA TABLA (Delegación de eventos)
const tbody = document.getElementById('portsTableBody');
if (tbody) {
  tbody.addEventListener('click', async (e: Event) => {
    const target = e.target as HTMLElement;

    // Si hicimos clic en el botón de Liberar
    if (target.classList.contains('kill-btn')) {
      const pid = target.getAttribute('data-pid');
      const name = target.getAttribute('data-name');
      
      console.error(`💥 INTENTANDO MATAR PID: ${pid} (${name})`); // Usamos error para forzar que se vea
      target.innerText = "Matando..."; // Cambiamos el texto para ver que JS reacciona

      try {
        const respuesta = await invoke<string>('kill_process', { pid: pid });
        console.error("✅ ÉXITO:", respuesta);
        loadPorts(); // Recargamos la tabla al instante
      } catch (err) {
        console.error("❌ FALLO AL MATAR:", err);
      }
    }

    // Si hicimos clic en la estrella de Favorito
    if (target.classList.contains('fav-btn')) {
      const port = Number(target.getAttribute('data-port'));
      await invoke('toggle_favorite', { port: port });
      loadPorts();
    }
  });
}

// 2. OBTENER DATOS DE RUST
async function loadPorts() {
  try {
    allPorts = await invoke<PortProcess[]>('get_ports');
    
    const searchInput = document.getElementById('searchInput') as HTMLInputElement | null;
    const query = searchInput ? searchInput.value.toLowerCase() : '';

    if (query) {
      const filtered = allPorts.filter(p => 
        p.port.toString().includes(query) || p.name.toLowerCase().includes(query)
      );
      renderTable(filtered);
    } else {
      renderTable(allPorts);
    }
  } catch (error) {
    console.error("Error crítico cargando puertos:", error);
  }
}

// 3. DIBUJAR LA TABLA (Ahora es puro texto, muchísimo más rápido)
function renderTable(ports: PortProcess[]) {
  if (!tbody) return; 

  const html = ports.map(p => `
    <tr>
      <td class="fav-btn" data-port="${p.port}" style="cursor: pointer; font-size: 1.2em;">
        ${p.is_favorite ? '⭐' : '☆'}
      </td>
      <td>${p.port}</td>
      <td>${p.name}</td>
      <td>${p.pid}</td>
      <td>
        <button class="kill-btn" data-pid="${p.pid}" data-name="${p.name}">Liberar</button>
      </td>
    </tr>
  `).join('');

  tbody.innerHTML = html;
}

// 4. BUSCADOR
const searchInput = document.getElementById('searchInput') as HTMLInputElement | null;
if (searchInput) {
  searchInput.addEventListener('input', (e: Event) => {
    const target = e.target as HTMLInputElement;
    const query = target.value.toLowerCase();
    
    const filtered = allPorts.filter(p => 
      p.port.toString().includes(query) || p.name.toLowerCase().includes(query)
    );
    renderTable(filtered);
  });
}

// Iniciar
loadPorts();
setInterval(loadPorts, 5000);