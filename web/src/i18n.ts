import type { Text } from "./scene.ts";

export type Lang = keyof Text;

const es = {
  tagline: "Qué quebradas y ríos despiertan con la lluvia",
  past: "Solo eventos pasados. Esto no es un aviso de peligro.",
  official: "En una emergencia sigue a SENAPRED",
  none: "Todavía no hay ningún evento publicado.",
  loading: "Calculando…",
  failed: "No se pudo mostrar el evento.",
  play: "Reproducir",
  pause: "Pausar",
  time: "Hora",
  rain: "Cuánta lluvia",
  asHappened: "como ocurrió",
  changed: "Lluvia cambiada: esto no ocurrió.",
  wakes: "Cuándo llega el agua",
  dry: "sin agua hasta aquí",
  shallow: "poca agua",
  deep: "honda",
  veryDeep: "muy honda",
  limits: "Qué tan fiable es",
  sources: "Fuentes y cómo se calcula",
  method:
    "Aguas someras en dos dimensiones sobre el relieve, calculadas en tu teléfono. No se envía ningún dato.",
  map: "Mapa del relieve y del agua",
  observed: "Rayado: donde el satélite vio el suelo cambiado (barro) después",
  sea: "mar",
  other: "English",
};

const en: typeof es = {
  tagline: "Which ravines and rivers wake up with the rain",
  past: "Past events only. This is not a hazard warning.",
  official: "In an emergency follow SENAPRED (Chile's disaster agency)",
  none: "No event has been published yet.",
  loading: "Computing…",
  failed: "The event could not be shown.",
  play: "Play",
  pause: "Pause",
  time: "Time",
  rain: "How much rain",
  asHappened: "as it happened",
  changed: "Rain changed: this did not happen.",
  wakes: "When the water arrives",
  dry: "no water so far",
  shallow: "shallow",
  deep: "deep",
  veryDeep: "very deep",
  limits: "How far to trust this",
  sources: "Sources and method",
  method:
    "Two-dimensional shallow water flow over the terrain, computed on your phone. Nothing is sent anywhere.",
  map: "Map of terrain and water",
  observed: "Hatched: where the satellite saw the ground changed (mud) afterwards",
  sea: "sea",
  other: "Español",
};

export const strings: Record<Lang, typeof es> = { es, en };
