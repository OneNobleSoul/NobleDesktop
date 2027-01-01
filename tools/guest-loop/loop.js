// Misbehaves in the two ways that could stop the desk. The app has to halt this widget and stay usable.
'use strict';

const modes = {
  loop() { for (;;); },
  /** Every picture is a request of its own, which the thread of the windows has to take. */
  flood(number = 0) {
    for (let i = 0; i < 100; i++) new Image().src = `missing-${number + i}.png`;
    setTimeout(modes.flood, 0, number + 100);
  },
};

let isRunning = false;
noble.on('state', ({ options }) => {
  if (isRunning) return;
  isRunning = true;
  document.getElementById('status').textContent = options.mode;
  // First the widget is well for a moment, so it is not taken for one that never started.
  setTimeout(modes[options.mode], 2000);
});
