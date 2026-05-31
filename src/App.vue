<template>
  <div class="min-h-screen bg-slate-900 text-slate-100 font-sans selection:bg-emerald-500 selection:text-white pb-10">
    <header class="border-b border-slate-800 bg-slate-900/50 p-6 backdrop-blur-sm sticky top-0 z-10">
      <div class="max-w-4xl mx-auto flex justify-between items-center">
        <div>
          <h1 class="text-2xl font-bold bg-gradient-to-r from-emerald-400 to-cyan-400 bg-clip-text text-transparent">
            Tamtek Clipper
          </h1>
          <p class="text-sm text-slate-400 mt-1">Batch Video Processor 9:16</p>
        </div>
        <div class="flex items-center gap-2">
          <span class="relative flex h-3 w-3">
            <span :class="isActivated ? 'bg-emerald-400' : 'bg-rose-500'" class="animate-ping absolute inline-flex h-full w-full rounded-full opacity-75"></span>
            <span :class="isActivated ? 'bg-emerald-500' : 'bg-rose-600'" class="relative inline-flex rounded-full h-3 w-3"></span>
          </span>
          <span class="text-sm text-slate-300">{{ isActivated ? 'Lisensi Aktif (Offline)' : 'Belum Aktivasi' }}</span>
        </div>
      </div>
    </header>

    <main class="max-w-4xl mx-auto p-6 mt-6 space-y-6">
      
      <div v-if="!isActivated" class="bg-slate-800 rounded-xl p-6 border border-slate-700 shadow-xl">
        <h2 class="text-lg font-semibold text-white mb-4">Aktivasi Device</h2>
        <div class="flex gap-4">
          <input v-model="licenseKey" type="text" placeholder="Masukkan License Key..." class="flex-1 bg-slate-900 border border-slate-700 rounded-lg px-4 py-2.5 text-slate-300 focus:outline-none focus:border-emerald-500">
          <button @click="activateLicense" class="bg-emerald-500 hover:bg-emerald-600 text-white font-medium px-6 py-2.5 rounded-lg transition-colors cursor-pointer">Aktivasi</button>
        </div>
        <p class="mt-3 text-sm text-amber-400">{{ statusMessage }}</p>
      </div>

      <div v-else class="bg-slate-800 rounded-xl p-6 border border-slate-700 shadow-xl space-y-6">
        
        <div>
          <label class="block text-sm font-medium text-slate-300 mb-2">Pilih Video Source</label>
          <div class="flex gap-4 items-center">
            <button @click="browseVideo" class="bg-slate-700 hover:bg-slate-600 text-white font-medium px-4 py-2.5 rounded-lg transition-colors border border-slate-600 cursor-pointer">
              Browse Video
            </button>
            <span class="text-sm text-slate-400 truncate">{{ selectedVideo || 'Belum ada video dipilih...' }}</span>
          </div>
        </div>

        <div>
          <div class="flex justify-between items-center mb-4">
            <label class="block text-sm font-medium text-slate-300">Time Frames (Mulai - Selesai)</label>
            <div class="flex gap-2">
              <input type="file" accept=".csv" ref="csvInput" @change="handleCSVUpload" class="hidden" />
              
              <button @click="$refs.csvInput.click()" class="text-sm bg-cyan-500/20 text-cyan-400 hover:bg-cyan-500/30 px-3 py-1.5 rounded-lg transition-colors cursor-pointer border border-cyan-500/30">
                📥 Import CSV
              </button>
              
              <button @click="addTimeframe" class="text-sm bg-emerald-500/20 text-emerald-400 hover:bg-emerald-500/30 px-3 py-1.5 rounded-lg transition-colors cursor-pointer border border-emerald-500/30">
                + Tambah Waktu
              </button>
            </div>
          </div>
          
          <div class="space-y-3">
            <div v-for="(frame, index) in timeframes" :key="index" class="flex gap-4 items-center">
              <span class="text-slate-500 font-mono w-6">{{ index + 1 }}.</span>
              <input v-model="frame.start" type="text" placeholder="00:01:00" class="flex-1 bg-slate-900 border border-slate-700 rounded-lg px-4 py-2 text-slate-300 focus:outline-none focus:border-emerald-500 font-mono">
              <span class="text-slate-500">-</span>
              <input v-model="frame.end" type="text" placeholder="00:02:00" class="flex-1 bg-slate-900 border border-slate-700 rounded-lg px-4 py-2 text-slate-300 focus:outline-none focus:border-emerald-500 font-mono">
              
              <button v-if="timeframes.length > 1" @click="removeTimeframe(index)" class="text-rose-400 hover:text-rose-300 p-2 cursor-pointer" title="Hapus">
                <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"></path><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path></svg>
              </button>
              <div v-else class="w-9"></div> </div>
          </div>
        </div>

        <button @click="startRender" :disabled="isRendering" class="w-full bg-emerald-500 hover:bg-emerald-600 disabled:bg-slate-600 disabled:cursor-not-allowed text-white font-bold py-3 rounded-lg transition-colors shadow-lg mt-6 cursor-pointer">
          {{ isRendering ? 'Memproses Render...' : 'Mulai Potong Otomatis (Batch)' }}
        </button>
        <p class="text-sm mt-2 text-center" :class="isRendering ? 'text-amber-400' : 'text-emerald-400'">
          {{ renderStatus }}
        </p>

      </div>
    </main>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

// State
const isActivated = ref(false);
const licenseKey = ref('');
const statusMessage = ref('');
const hwid = ref('');

const selectedVideo = ref('');
const renderStatus = ref('');
const isRendering = ref(false);

// Array untuk menyimpan banyak timeframe sekaligus
const timeframes = ref([{ start: '', end: '' }]);
const csvInput = ref(null);
const addTimeframe = () => timeframes.value.push({ start: '', end: '' });
const removeTimeframe = (index) => timeframes.value.splice(index, 1);

onMounted(async () => {
  try {
    hwid.value = await invoke('get_hardware_id');
    
    // SISTEM OFFLINE: Cek apakah token dan expired date tersimpan di komputer
    const token = localStorage.getItem('tamtek_lic_token');
    const expired = localStorage.getItem('tamtek_lic_expired');
    
    if (token && expired) {
      const now = new Date();
      const expiredDate = new Date(expired);
      if (expiredDate > now) {
        isActivated.value = true; // Langsung masuk tanpa login!
      } else {
        statusMessage.value = "Lisensi telah habis masa aktifnya.";
      }
    }
  } catch (error) {
    statusMessage.value = "Error Hardware ID: " + error;
  }
});

const handleCSVUpload = (event) => {
  const file = event.target.files[0];
  if (!file) return;

  const reader = new FileReader();
  reader.onload = (e) => {
    const text = e.target.result;
    
    // Pecah teks berdasarkan baris baru (enter)
    const lines = text.split(/\r?\n/);
    const newFrames = [];
    
    lines.forEach(line => {
      // Pecah baris berdasarkan koma (format: start,end)
      const parts = line.split(',');
      if (parts.length >= 2) {
        const start = parts[0].trim();
        const end = parts[1].trim();
        
        // Pastikan datanya tidak kosong
        if (start && end) {
          newFrames.push({ start, end });
        }
      }
    });

    if (newFrames.length > 0) {
      timeframes.value = newFrames; // Timpa form dengan data dari CSV
      renderStatus.value = `Berhasil memuat ${newFrames.length} jadwal dari CSV!`;
    } else {
      renderStatus.value = "Format CSV kosong atau tidak valid.";
    }
    
    // Reset input agar file yang sama bisa dipilih lagi nanti
    event.target.value = '';
  };
  
  reader.readAsText(file);
};

const activateLicense = async () => {
  if (!licenseKey.value) return;
  statusMessage.value = "Memeriksa ke server...";
  
  const formData = new FormData();
  formData.append('action', 'activate');
  formData.append('license_key', licenseKey.value);
  formData.append('hwid', hwid.value);

  try {
    const response = await fetch('https://tamtek.id/clipper/license_api.php', { method: 'POST', body: formData });
    const result = await response.json();

    if (result.status === 'success') {
      isActivated.value = true;
      // Simpan data di hardisk pengguna untuk akses offline berikutnya
      localStorage.setItem('tamtek_lic_token', result.offline_token);
      localStorage.setItem('tamtek_lic_expired', result.expired_at);
    } else {
      statusMessage.value = result.message;
    }
  } catch (error) {
    statusMessage.value = "Gagal menghubungi server. Butuh koneksi internet untuk aktivasi pertama.";
  }
};

const browseVideo = async () => {
  try {
    const file = await open({
      multiple: false, directory: false,
      filters: [{ name: 'Video', extensions: ['mp4', 'mkv', 'mov', 'avi'] }]
    });
    if (file) selectedVideo.value = typeof file === 'string' ? file : file.path;
  } catch (error) {
    renderStatus.value = "Gagal memuat Finder.";
  }
};

const startRender = async () => {
  if (!selectedVideo.value) {
    renderStatus.value = "Pilih video terlebih dahulu!";
    return;
  }

  // Saring timeframe yang kosong
  const validFrames = timeframes.value.filter(t => t.start && t.end);
  if (validFrames.length === 0) {
    renderStatus.value = "Isi minimal 1 timeframe dengan lengkap!";
    return;
  }

  isRendering.value = true;
  let successCount = 0;

  // Proses Looping untuk merender secara berurutan (Batching)
  for (let i = 0; i < validFrames.length; i++) {
    const frame = validFrames[i];
    renderStatus.value = `Merender Clip ${i + 1} dari ${validFrames.length}...`;
    
    // Penamaan file: contoh "video_clip_1.mp4", "video_clip_2.mp4"
    const outputPath = selectedVideo.value.replace(/\.[^/.]+$/, "") + `_clip_${i + 1}.mp4`;

    try {
      await invoke('process_video_clip', {
        inputPath: selectedVideo.value,
        outputPath: outputPath,
        startTime: frame.start,
        endTime: frame.end
      });
      successCount++;
    } catch (error) {
      renderStatus.value = `Gagal di Clip ${i + 1}: ${error}`;
      isRendering.value = false;
      return; // Berhenti kalau ada error di salah satu proses
    }
  }

  renderStatus.value = `Selesai! Berhasil memotong ${successCount} video.`;
  isRendering.value = false;
};
</script>