(function () {
  'use strict';

  function invoke(cmd, args) {
    return window.__TAURI__.core.invoke(cmd, args || {});
  }

  var $ = function (id) { return document.getElementById(id); };

  var viewLogin = $('viewLogin');
  var viewServer = $('viewServer');
  var viewDashboard = $('viewDashboard');

  function tampilkan(view) {
    [viewLogin, viewServer, viewDashboard].forEach(function (v) { v.classList.add('hidden'); });
    view.classList.remove('hidden');
  }

  function tunjukErrorLogin(pesan) {
    var kotak = $('errLogin');
    $('errLoginTeks').textContent = pesan;
    kotak.classList.remove('hidden');
    // paksa reflow supaya animasi goyang bisa diulang kalau error beruntun
    kotak.style.animation = 'none';
    void kotak.offsetWidth;
    kotak.style.animation = '';
  }

  function sembunyikanErrorLogin() {
    $('errLogin').classList.add('hidden');
  }

  /* ---------------- alur awal ---------------- */
  async function mulai() {
    var server = await invoke('get_base_url');
    if (!server) {
      $('inputServer').value = '';
      tampilkan(viewServer);
      return;
    }
    // Sudah pernah login di sesi aplikasi sebelumnya? Backend pakai cookie sesi PHP biasa
    // yang tidak disimpan permanen oleh app ini (demi keamanan), jadi selalu mulai dari
    // layar login -- bukan bug, memang begitu didesain (mirip logout otomatis saat app ditutup).
    tampilkan(viewLogin);
  }

  /* ---------------- ganti server ---------------- */
  $('btnGantiServer').addEventListener('click', async function () {
    $('inputServer').value = (await invoke('get_base_url')) || '';
    tampilkan(viewServer);
  });
  $('btnBatalServer').addEventListener('click', function () { tampilkan(viewLogin); });
  $('btnSimpanServer').addEventListener('click', async function () {
    var v = $('inputServer').value.trim();
    if (!v) return;
    if (!/^https?:\/\//i.test(v)) v = 'https://' + v;
    try {
      await invoke('set_base_url', { url: v });
      tampilkan(viewLogin);
    } catch (e) {
      alert(typeof e === 'string' ? e : 'Gagal menyimpan alamat server.');
    }
  });

  /* ---------------- login ---------------- */
  $('formLogin').addEventListener('submit', async function (e) {
    e.preventDefault();
    sembunyikanErrorLogin();
    var btn = $('btnLogin');
    var username = $('username').value.trim();
    var password = $('password').value;
    if (!username || !password) return;
    btn.disabled = true; btn.textContent = 'Memeriksa...';
    try {
      var res = await invoke('login', { username: username, password: password });
      if (res && res.sukses) {
        $('password').value = '';
        await muatDashboard();
      } else {
        tunjukErrorLogin((res && res.pesan) || 'Username atau password salah.');
      }
    } catch (err) {
      tunjukErrorLogin(typeof err === 'string' ? err : 'Tidak bisa menghubungi server.');
    } finally {
      btn.disabled = false; btn.textContent = 'Masuk';
    }
  });

  /* ---------------- dashboard ---------------- */
  function badgeInfo(aksi) {
    switch (aksi) {
      case 'mulai': return { label: 'Siap Dikerjakan', kelas: 'badge-kuning' };
      case 'lanjut': return { label: 'Sedang Berlangsung', kelas: 'badge-hijau' };
      case 'selesai': return { label: 'Selesai', kelas: 'badge-netral' };
      case 'belum_waktunya': return { label: 'Belum Waktunya', kelas: 'badge-netral' };
      case 'sesi_ditolak': return { label: 'Sesi Ditolak', kelas: 'badge-merah' };
      default: return { label: 'Nonaktif', kelas: 'badge-netral' };
    }
  }

  function escapeHtml(s) {
    return String(s == null ? '' : s).replace(/[&<>"']/g, function (c) {
      return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
    });
  }

  function renderKartu(u) {
    var b = badgeInfo(u.aksi);
    var bisaMulai = u.aksi === 'mulai' || u.aksi === 'lanjut';
    var html = '';
    html += '<div class="kartu-ujian fade-in-up">';
    html += '  <div class="baris-atas">';
    html += '    <div><p class="nama-ujian">' + escapeHtml(u.nama_ujian) + '</p>';
    html += '        <p class="mapel-ujian">' + escapeHtml(u.mapel) + '</p></div>';
    html += '    <span class="badge-aksi ' + b.kelas + '">' + b.label + '</span>';
    html += '  </div>';
    html += '  <div class="baris-info">';
    html += '    <span>' + escapeHtml(u.tanggal_label || u.tanggal || '') + '</span>';
    html += '    <span>' + escapeHtml(u.jam_mulai) + '-' + escapeHtml(u.jam_selesai) + '</span>';
    html += '  </div>';
    if (u.info_sesi) html += '  <div class="sesi-info">Sesi: ' + escapeHtml(u.info_sesi) + '</div>';
    if (u.pesan_sesi) html += '  <div class="pesan-sesi">' + escapeHtml(u.pesan_sesi) + '</div>';
    if (u.nilai != null) html += '  <div class="kotak-nilai">Nilai: ' + u.nilai + '</div>';
    if (bisaMulai) {
      html += '  <button class="btn-mulai" data-ujian-id="' + u.id + '">' +
        (u.aksi === 'lanjut' ? 'Lanjutkan Ujian' : 'Mulai Ujian') + '</button>';
    }
    html += '</div>';
    return html;
  }

  async function muatDashboard() {
    tampilkan(viewDashboard);
    $('muatDashboard').classList.remove('hidden');
    $('kosong').classList.add('hidden');
    try {
      var res = await invoke('dashboard');
      if (!res || !res.sukses) {
        if (res && res.pesan && /sesi habis|login lagi/i.test(res.pesan)) {
          tampilkan(viewLogin);
          return;
        }
        alert((res && res.pesan) || 'Gagal memuat dashboard.');
        return;
      }
      var s = res.siswa || {};
      $('namaSiswa').textContent = s.nama || '-';
      $('kelasSiswa').textContent = s.kelas || '-';
      var avatarWrap = $('avatarWrap');
      if (s.foto) {
        avatarWrap.innerHTML = '<img src="' + encodeURI(s.foto) + '" alt="">';
      } else {
        avatarWrap.innerHTML = '<span>' + escapeHtml((s.nama || '?').charAt(0).toUpperCase()) + '</span>';
      }

      var daftar = res.ujian || [];
      var kontainer = $('daftarUjian');
      if (!daftar.length) {
        kontainer.innerHTML = '';
        $('kosong').classList.remove('hidden');
      } else {
        kontainer.innerHTML = daftar.map(renderKartu).join('');
        kontainer.querySelectorAll('.btn-mulai').forEach(function (btn) {
          btn.addEventListener('click', function () {
            var id = parseInt(btn.getAttribute('data-ujian-id'), 10);
            bukaUjian(id, btn);
          });
        });
      }
    } catch (err) {
      alert(typeof err === 'string' ? err : 'Tidak bisa menghubungi server.');
    } finally {
      $('muatDashboard').classList.add('hidden');
    }
  }

  async function bukaUjian(ujianId, btn) {
    if (btn) { btn.disabled = true; btn.textContent = 'Membuka...'; }
    try {
      await invoke('buka_ujian', { ujianId: ujianId });
    } catch (err) {
      alert(typeof err === 'string' ? err : 'Gagal membuka ujian.');
    } finally {
      if (btn) { btn.disabled = false; }
    }
  }

  $('btnRefresh').addEventListener('click', muatDashboard);
  $('btnRefreshKosong').addEventListener('click', muatDashboard);
  $('btnLogout').addEventListener('click', async function () {
    try { await invoke('logout'); } catch (e) {}
    tampilkan(viewLogin);
  });

  mulai();
})();
