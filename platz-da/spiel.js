'use strict';

(() => {
  const { levels, unhappy, move, hint } = PlatzDa;
  const $ = selector => document.querySelector(selector);
  const slots = ['oben links', 'oben in der Mitte', 'oben rechts',
    'unten links', 'unten in der Mitte', 'unten rechts'];
  const startText = 'Zieh die Köpfe auf die passenden Sitze!';
  const empty = () => Array(6).fill(null);
  const modal = $('dialog');
  const sign = $('#status');
  const storeKey = 'platz-da-v1';
  let saved = {};
  try { saved = JSON.parse(localStorage.getItem(storeKey)) || {}; } catch {}
  let number = Number.isInteger(saved.number) && levels[saved.number] ? saved.number : 0;
  let muted = saved.muted === true;
  const finished = new Set(Array.isArray(saved.finished) ? saved.finished : []);
  let seats = empty();
  let selected = null;
  let drag = null;
  let handledPointer = false;
  let sound;

  function save() {
    try {
      localStorage.setItem(storeKey, JSON.stringify({ number, finished: [...finished], muted }));
    } catch { /* Auch offline mit gesperrtem Speicher spielbar. */ }
  }

  function pop(pitch = 460, end = 720) {
    if (muted || !window.AudioContext) return;
    sound ??= new AudioContext();
    if (sound.state === 'suspended') sound.resume().catch(() => {});
    const now = sound.currentTime;
    const osc = sound.createOscillator();
    const gain = sound.createGain();
    osc.frequency.setValueAtTime(pitch, now);
    osc.frequency.exponentialRampToValueAtTime(end, now + .1);
    gain.gain.setValueAtTime(.001, now);
    gain.gain.exponentialRampToValueAtTime(.09, now + .009);
    gain.gain.exponentialRampToValueAtTime(.001, now + .16);
    osc.connect(gain).connect(sound.destination);
    osc.start(now);
    osc.stop(now + .17);
  }

  function soundIcon() {
    $('#sound use').setAttribute('href', muted ? '#quiet' : '#volume');
    $('#sound').setAttribute('aria-label', muted ? 'Ton einschalten' : 'Ton ausschalten');
  }

  // Sichtfenster in den gemeinsamen Figurenbogen. Die Konturen trennen
  // benachbarte Frisuren, deren rechteckige Ausschnitte sich überschneiden.
  const portraits = {
    Ida:    [12, 0, 420, '#cf480e'],
    Ben:    [422, 20, 400, '#006cba'],
    Otto:   [834, 38, 420, '#296a80'],
    Mia:    [10, 429, 416, '#b73776', '0 0,100% 0,100% 45%,92% 63%,94% 80%,100% 100%,0 100%'],
    Tom:    [400, 423, 426, '#db3327', '6% 0,100% 0,100% 100%,0 100%,0 59%,8% 49%'],
    Lila:   [827, 426, 427, '#8135a2'],
    Stella: [0, 831, 436, '#c12667', '0 0,100% 0,100% 44%,94% 54%,100% 66%,100% 100%,0 100%'],
    Leo:    [420, 844, 400, '#037b76', '6% 0,100% 0,100% 100%,0 100%,0 49%,6% 42%'],
    Rosa:   [818, 830, 438, '#ae3046'],
  };
  function head(name) {
    const [x, y, size, , clip] = portraits[name];
    const mask = clip ? 'style="clip-path:polygon(' + clip + ')"' : '';
    return `<svg class="head" aria-hidden="true" viewBox="${x} ${y} ${size} ${size}" ${mask}>
      <use href="#portraits"/></svg>`;
  }

  const digits = {
    0:[14,17,19,21,25,17,14], 1:[4,12,4,4,4,4,14], 2:[14,17,1,6,8,16,31],
    3:[30,1,1,14,1,1,30], 4:[2,6,10,18,31,2,2], 5:[31,16,16,30,1,1,30],
    6:[14,16,16,30,17,17,14], 7:[31,1,2,4,8,8,8], 8:[14,17,17,14,17,17,14],
    9:[14,17,17,15,1,1,14], L:[16,16,16,16,16,16,31], I:[14,4,4,4,4,4,14],
    N:[17,25,25,21,19,19,17], E:[31,16,16,30,16,16,31], K:[17,18,20,24,20,18,17],
    O:[14,17,17,17,17,17,14],
  };
  function route(cinema) {
    const text = (cinema ? 'KINO ' : 'LINIE ') + String(number + 1).padStart(2, '0');
    let dots = '';
    [...text].forEach((letter, n) => {
      digits[letter]?.forEach((bits, y) => {
        for (let x = 0; x < 5; x++) {
          if (bits & (16 >> x)) {
            const cx = 120 + (n - (text.length - 1) / 2) * 29 + (x - 2) * 4.3;
            dots += `<circle cx="${cx}" cy="${7 + y * 4.3}" r="1.92"/>`;
          }
        }
      });
    });
    $('#route').innerHTML = dots;
  }

  function load(index) {
    number = index;
    seats = empty();
    selected = null;
    const level = levels[number];
    document.body.classList.toggle('cinema', level.cinema);
    $('#levels span').textContent = 'Level ' + (number + 1);
    route(level.cinema);
    const buttons = level.guests.map(({ name, text }) =>
      `<button class="guest" data-name="${name}" style="--accent:${portraits[name][3]}">
        <span class="avatar">${head(name)}</span>
        <span class="bubble"><b>${name}</b>${text}</span>
      </button>`);
    $('#first').innerHTML = buttons.slice(0, 3).join('');
    $('#second').innerHTML = buttons.slice(3).join('');
    $('#seats').innerHTML = slots.map((_, i) =>
      `<button class="seat" data-index="${i}"><svg class="chair" aria-hidden="true"><use href="#seat"/></svg></button>`
    ).join('');
    render();
    save();
  }

  function guest(name) { return levels[number].guests.find(person => person.name === name); }

  function render(message = startText) {
    sign.textContent = message;
    $('#counter span').textContent = seats.filter(Boolean).length + ' / 6';
    document.querySelectorAll('.guest').forEach(button => {
      const { name } = button.dataset;
      const i = seats.indexOf(name);
      button.classList.toggle('aboard', i !== -1);
      button.classList.toggle('selected', selected === name);
      button.setAttribute('aria-pressed', selected === name);
      button.setAttribute('aria-label', name + '. ' + guest(name).text + (i === -1 ? '' : ' Sitzt ' + slots[i]));
    });
    document.querySelectorAll('.seat').forEach((button, i) => {
      const name = seats[i];
      button.classList.toggle('taken', !!name);
      button.classList.toggle('selected', !!name && name === selected);
      button.setAttribute('aria-label', 'Sitz ' + slots[i] + (name ? ' mit ' + name : ', frei'));
      if (button.dataset.name !== (name || '')) {
        button.dataset.name = name || '';
        button.querySelector('.head')?.remove();
        if (name) button.insertAdjacentHTML('beforeend', head(name));
      }
    });
  }

  function place(name, target) {
    seats = move(seats, name, target);
    selected = null;
    pop(target === -1 ? 450 : 340, target === -1 ? 260 : 660);
    render(seats.includes(null) ? startText : 'Alle sitzen! Sind alle zufrieden?');
    if (target >= 0) animate($('#seats').children[target], 'bounce');
  }

  function animate(element, effect) {
    element.classList.remove('pulse', 'bounce', 'shake');
    void element.offsetWidth;
    element.classList.add(effect);
  }

  function select(name) {
    selected = selected === name ? null : name;
    pop(370, 460);
    render(selected ? 'Wähle einen Sitz für ' + selected + '!' : startText);
  }

  // Taps, Mausklicks und Tastatur lösen dieselben Button-Aktionen aus.
  function activate(button) {
    const { name, index } = button.dataset;
    if (index === undefined) {
      if (selected === name && seats.includes(name)) place(name, -1);
      else select(name);
    } else if (selected) {
      place(selected, name === selected ? -1 : Number(index));
    } else if (name) {
      select(name);
    } else {
      render('Wähle zuerst einen Kopf aus!');
    }
  }
  $('.stage').addEventListener('click', event => {
    if (handledPointer && event.detail) return;
    const button = event.target.closest('button');
    if (button) activate(button);
  });

  function cancelDrag() {
    drag?.ghost?.remove();
    drag?.button.classList.remove('picked');
    drag?.target?.classList.remove('target');
    document.body.classList.remove('dragging');
    drag = null;
  }

  $('.stage').addEventListener('pointerdown', event => {
    if (drag || !event.isPrimary || event.button !== 0) return;
    handledPointer = false;
    const button = event.target.closest('button');
    if (!button) return;
    button.setPointerCapture(event.pointerId);
    drag = { button, name: button.dataset.name, id: event.pointerId, x: event.clientX, y: event.clientY };
  });

  function track(event) {
    if (drag?.id !== event.pointerId || !drag.name) return;
    const { clientX: x, clientY: y } = event;
    if (!drag.ghost) {
      if (Math.hypot(x - drag.x, y - drag.y) < 6) return;
      const ghost = document.createElement('div');
      ghost.className = 'drag';
      ghost.style.width = $('.seat').getBoundingClientRect().width + 'px';
      ghost.innerHTML = head(drag.name);
      document.body.append(ghost);
      drag.ghost = ghost;
      document.body.classList.add('dragging');
      drag.button.classList.add('picked');
    }
    drag.ghost.style.transform = `translate(${x}px, ${y}px) translate(-50%, -${event.pointerType === 'touch' ? 77 : 50}%)`;
    const over = document.elementFromPoint(x, y)?.closest('.seat, .guest');
    const target = over?.matches('.seat') || over?.dataset.name === drag.name ? over : null;
    if (drag.target !== target) {
      drag.target?.classList.remove('target');
      drag.target = target;
      target?.classList.add('target');
    }
  }
  $('.stage').addEventListener('pointermove', track);
  $('.stage').addEventListener('pointerup', event => {
    if (drag?.id !== event.pointerId) return;
    track(event);
    const { name, target, ghost, button } = drag;
    cancelDrag();
    // Nach einer Wischgeste senden Touch-Browser nicht immer ein click-Ereignis.
    // Zeigereingaben hier verarbeiten, native Klicks für die Tastatur belassen.
    handledPointer = true;
    if (!ghost) {
      if (button.contains(document.elementFromPoint(event.clientX, event.clientY))) activate(button);
      return;
    }
    if (target?.matches('.seat')) place(name, Number(target.dataset.index));
    else if (target && seats.includes(name)) place(name, -1);
  });
  $('.stage').addEventListener('lostpointercapture', cancelDrag);
  window.addEventListener('blur', cancelDrag);
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && !modal.open) {
      cancelDrag();
      selected = null;
      render();
    }
  });

  function show(title, content, action, callback) {
    $('#modalTitle').textContent = title;
    $('#modalBody').innerHTML = content;
    if (action) {
      const button = document.createElement('button');
      button.textContent = action;
      button.className = 'key primary';
      button.onclick = () => {
        modal.close();
        callback?.();
      };
      $('#modalBody').append(button);
    }
    if (!modal.open) modal.showModal();
  }
  $('#dismiss').onclick = () => modal.close();
  modal.onclick = event => {
    if (event.target !== modal) return;
    const box = modal.getBoundingClientRect();
    if (event.clientX < box.left || event.clientX > box.right ||
        event.clientY < box.top || event.clientY > box.bottom) modal.close();
  };

  function chooseLevel() {
    const groups = ['Bus', 'Kino'].map((title, group) => {
      const buttons = levels.map(({ cinema }, i) => {
        if (cinema !== !!group) return '';
        const done = finished.has(i);
        return `<button class="key level" data-level="${i}" aria-label="Level ${i + 1}${done ? ', gelöst' : ''}"
          aria-current="${number === i}">${i + 1}${done ? '<svg class="icon"><use href="#check"/></svg>' : ''}</button>`;
      });
      return `<h3>${title}</h3><div class="choices">${buttons.join('')}</div>`;
    });
    show('Level wählen', groups.join('') + `<p>${finished.size} von ${levels.length} gelöst</p>`);
    modal.querySelectorAll('.level').forEach(button => {
      button.onclick = () => {
        modal.close();
        const next = Number(button.dataset.level);
        if (next !== number) load(next);
      };
    });
  }
  $('#levels').onclick = chooseLevel;
  $('#sound').onclick = () => {
    muted = !muted;
    soundIcon();
    pop();
    save();
  };
  $('#help').onclick = () => {
    show('So geht’s', `
      <ol>
        <li>Lies die Wünsche. Zieh jeden Kopf auf einen Sitz oder tippe erst den Kopf und dann den Sitz an.</li>
        <li>„Neben“ heißt direkt links oder rechts in derselben Reihe. ${levels[number].cinema
          ? 'Am Rand sind die Plätze ganz links und ganz rechts.'
          : 'Fensterplätze sind ganz links und ganz rechts.'}</li>
        <li>Zieh einen Kopf auf einen besetzten Sitz zum Tauschen. Tippe zweimal auf einen sitzenden Kopf, um ihn zurückzuholen.</li>
        <li>Wenn alle sitzen, tippe auf <strong>Prüfen</strong>. Die Glühbirne gibt dir einen Tipp.</li>
      </ol>`, 'Los geht’s!');
  };
  $('#resetLevel').onclick = () => {
    if (seats.every(s => !s)) {
      selected = null;
      render('Alle Plätze sind frei!');
      return;
    }
    show('Neu anfangen?', '<p>Alle sechs Plätze werden wieder frei.</p>', 'Sitze leeren', () => load(number));
  };
  $('#hint').onclick = () => {
    const tip = hint(levels[number], seats);
    if (!tip) {
      render('Alle sitzen gut. Jetzt prüfen!');
      return;
    }
    const { name, target } = tip;
    show('Ein Tipp', `<div class="portrait">${head(name)}</div>
      <p>Versuch es mit <strong>${name}</strong> auf dem Platz <strong>${slots[target]}</strong>.</p>`, 'Platz zeigen', () => {
      selected = name;
      render(name + ' passt ' + slots[target] + ' hin.');
      animate($('#seats').children[target], 'pulse');
    });
  };

  $('#verify').onclick = () => {
    selected = null;
    const missing = seats.filter(s => !s).length;
    if (missing) {
      render(missing === 1 ? 'Ein Platz ist noch frei!' : 'Noch ' + missing + ' freie Plätze!');
      document.querySelectorAll('.seat:not(.taken)').forEach(button => animate(button, 'pulse'));
      pop(380, 260);
      return;
    }
    const count = unhappy(levels[number], seats).length;
    if (count) {
      render(`${6 - count} von 6 sind zufrieden. Wer muss tauschen?`);
      animate($('#seats'), 'shake');
      pop(320, 130);
      return;
    }
    render('Alle sind zufrieden!');
    pop(460, 1100);
    const complete = !finished.has(number) && finished.size === levels.length - 1;
    finished.add(number);
    save();
    const collage = seats.map(name => head(name)).join('');
    const next = number + 1;
    const overview = complete || next === levels.length;
    const message = complete ? 'Du hast alle zwölf Rätsel gelöst!' :
      (levels[number].cinema ? 'Alle sind zufrieden. Film ab!' : 'Alle sind zufrieden. Gute Fahrt!');
    show(complete ? 'Alles geschafft!' : 'Perfekt!', `<div class="happy">${collage}</div>
      <p>${message}</p>`, overview ? 'Level wählen' : next === 6 ? 'Ab ins Kino!' : 'Nächstes Level',
      () => overview ? chooseLevel() : load(next));
  };

  soundIcon();
  load(number);
  // Der Straßenrand im Hintergrund liegt bei 80 % der Bildhöhe.
  const alignRoad = new ResizeObserver(() => {
    const bus = $('.board').getBoundingClientRect();
    const road = (bus.bottom + window.scrollY - bus.height * .02) / .835;
    document.body.style.setProperty('--scene', Math.ceil(road) + 'px');
  });
  alignRoad.observe($('.board'));
  alignRoad.observe($('main'));
})();
