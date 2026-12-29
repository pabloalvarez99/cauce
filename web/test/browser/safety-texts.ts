// Every text on the page that protects people, in one place. Written out here on
// purpose, not imported from the page: deleting or rewording one there must fail.
// `above` is what the text warns about; the text may not start lower than it.
// `when` says which page shows it: without computed water, with it (finished or not),
// with an unfinished run, or all of them.

export interface Safety {
  what: string;
  es: string;
  en: string;
  above: string;
  href?: { es: string; en: string };
  when?: "dry" | "water" | "partial";
  /** Shown once a town of this group is picked. */
  town?: "near" | "close" | "none";
  /** Must also be on a town's printed sheet, no lower than this. */
  print?: string;
}

const both = (url: string) => ({ es: url, en: url });

export const SAFETY: Safety[] = [
  {
    what: "what it does not do", print: "#towns",
    es: "Solo eventos pasados. Esto no es un aviso de peligro.",
    en: "Past events only. This is not a hazard warning.",
    above: "#event",
  },
  {
    what: "who to follow", print: "#towns",
    es: "En una emergencia sigue a SENAPRED",
    en: "In an emergency follow SENAPRED (Chile's disaster agency)",
    above: "#event",
    href: both("https://senapred.cl/"),
  },
  {
    what: "not validated",
    es: "El cálculo se quedó cuatro veces corto: para Licantén, junio de 2023, dio un máximo de 1.241 m³/s y se registraron al menos 5.300. No sirve para decidir en ríos grandes.",
    en: "The computation fell four times short: for Licantén, June 2023, it gave a peak of 1,241 m³/s and at least 5,300 were recorded. It is no good for deciding on large rivers.",
    above: "#event",
  },
  {
    what: "the limits of this event",
    es: "Reconstrucción, no un aviso. El agua que entra por el río es supuesta y no se sabe cuánto error tiene: ni el máximo ni la hora están comprobados. Que el mapa no muestre agua o barro en un lugar no significa que sea seguro.",
    en: "A reconstruction, not a warning. The water coming down the river is assumed and its error is unknown: neither the peak nor the timing has been checked. A place showing no water or mud on the map is not thereby safe.",
    above: "#chart",
  },
  {
    what: "no water computed",
    es: "Todavía no hay agua calculada que mostrar",
    en: "There is no computed water to show yet",
    above: "#chart",
    when: "dry",
  },
  {
    what: "estimated inflow, before there is water",
    es: "caudal estimado, no medido",
    en: "estimated inflow, not measured",
    above: "#chart",
    when: "dry",
  },
  {
    what: "estimated inflow",
    es: "caudal estimado, no medido",
    en: "Estimated inflow, not measured",
    above: "#chart",
    when: "water",
  },
  {
    what: "the water is a range of three estimates",
    es: "Calculado tres veces: con la mitad, con esa estimación y con una vez y media.",
    en: "Computed three times: with half of it, with that estimate and with one and a half times.",
    above: "#chart",
    when: "water",
  },
  {
    what: "a simpler method does better",
    es: "mirar solo la altura le gana al cálculo en 2 de 3 escenarios",
    en: "looking at height alone beats the computation in 2 of 3 scenarios",
    above: "#chart",
    when: "water",
  },
  {
    what: "the comparison with the satellite",
    es: "gana el método simple: mirar solo la altura",
    en: "the simple method wins: looking at height alone",
    above: "#dam",
    when: "water",
  },
  {
    what: "unfinished run",
    es: "Cálculo sin terminar",
    en: "Unfinished calculation",
    above: "#chart",
    when: "partial",
  },
  {
    what: "no data is not no mud",
    es: "Punteado: el satélite no pudo evaluar ahí. No significa que no hubo barro",
    en: "Dotted: the satellite could not evaluate there. It does not mean there was no mud",
    above: "#chart",
  },
  {
    what: "not reached is not safe",
    es: "Que el cálculo no llegue a un lugar no significa que el agua no haya llegado.",
    en: "If the calculation does not reach a place, that does not mean the water did not.",
    above: "#places",
  },
  {
    what: "the channel is an example",
    es: "canal de prueba de 100 m, no es un lugar real",
    en: "a 100 m test channel, not a real place",
    above: "#dam",
  },
  {
    what: "the channel does not prove a valley",
    es: "Acertar aquí no basta para confiar en un valle real",
    en: "Being right here is not enough to trust a real valley",
    above: "#dam",
  },
  {
    what: "way to the advice",
    es: "Qué hacer si vives junto a una quebrada",
    en: "What to do if you live next to a ravine",
    above: "#event",
    href: both("#ravine"),
  },
  {
    what: "stay informed", print: "#ravine ul",
    es: "Mantente informado sobre las condiciones de tiempo en www.meteochile.gob.cl y de alertas vigentes en www.senapred.cl",
    en: "Stay informed about weather forecasts and active alerts.",
    above: "#ravine ul",
  },
  { what: "weather office", print: "#ravine ul", es: "www.meteochile.gob.cl", en: "www.meteochile.gob.cl", above: "#ravine ul", href: both("https://www.meteochile.gob.cl") },
  { what: "alerts", print: "#ravine ul", es: "www.senapred.cl", en: "www.senapred.cl", above: "#ravine ul", href: both("https://www.senapred.cl") },
  {
    what: "whose advice it is", print: "#ravine ul",
    es: "Son las recomendaciones de SENAPRED",
    en: "These are the recommendations of SENAPRED",
    above: "#ravine ul",
  },
  {
    what: "where the advice comes from", print: "#ravine > p:last-child a",
    es: "Ver la página de SENAPRED sobre aluviones",
    en: "See SENAPRED's leaflet on mudslides",
    above: "#dam",
    href: {
      es: "https://senapred.cl/aluviones/",
      en: "https://bibliogrd.senapred.gob.cl/bitstream/handle/1671/8861/04_get_ready_with_senapred_mudslides_eng.pdf",
    },
  },
  {
    what: "the town list is not a risk map",
    es: "Esta lista no es un mapa de riesgo",
    en: "This list is not a risk map",
    above: "#town",
    print: "#town-docs",
  },
  {
    what: "not on the list is not safe",
    es: "La lista solo trae ciudades, pueblos y aldeas de Atacama: si tu lugar no aparece, no significa que estés a salvo.",
    en: "The list only has the cities, towns and villages of Atacama: if your place is not on it, that does not mean you are safe.",
    above: "#sheet",
    town: "near",
    print: "#town-docs",
  },
  {
    what: "a near town is a computed line",
    es: "Calculado a 200 m o menos; puede haber obras o errores del mapa.",
    en: "Computed at 200 m or less; there may be works or map errors.",
    above: "#town-docs",
    town: "near",
    print: "#town-docs",
  },
  {
    what: "a further town is a computed line",
    es: "Calculado entre 200 y 500 m; puede haber obras o errores del mapa.",
    en: "Computed between 200 and 500 m; there may be works or map errors.",
    above: "#town-docs",
    town: "close",
    print: "#town-docs",
  },
  {
    what: "no result is not safe",
    es: "No significa que sean seguros",
    en: "That does not mean they are safe",
    above: "#town-docs",
    town: "none",
    print: "#town-docs",
  },
  {
    what: "old maps may not be in force",
    es: "pueden no estar vigentes",
    en: "they may no longer be in force",
    above: "#print",
    town: "near",
  },
  {
    what: "whose population figures",
    es: "INE, Censo de Población y Vivienda 2024, CC BY-SA 4.0",
    en: "INE, Population and Housing Census 2024, CC BY-SA 4.0",
    above: "#dam",
    town: "near",
    print: "#ravine",
  },
  {
    what: "the line on the map is not water or danger",
    es: "no es agua ni una zona de peligro",
    en: "it is not water or a danger zone",
    above: "#town-docs",
    town: "near",
    print: "#town-docs",
  },
  {
    what: "number 131",
    es: "131 · Servicio de Atención Médico de Urgencias (SAMU)",
    en: "131 · Emergency medical service (SAMU)",
    above: "#ravine h3 ~ h3",
    href: both("tel:131"),
    print: "#ravine h3 ~ h3",
  },
  {
    what: "number 132",
    es: "132 · Bomberos",
    en: "132 · Fire brigade",
    above: "#ravine h3 ~ h3",
    href: both("tel:132"),
    print: "#ravine h3 ~ h3",
  },
  {
    what: "number 133",
    es: "133 · Fono Emergencias 133 de Carabineros de Chile",
    en: "133 · Carabineros (police) emergency line",
    above: "#ravine h3 ~ h3",
    href: both("tel:133"),
    print: "#ravine h3 ~ h3",
  },
  {
    what: "number 130",
    es: "130 · Número de emergencias de la Corporación Nacional Forestal (CONAF)",
    en: "130 · Forestry corporation (CONAF) emergency number",
    above: "#ravine h3 ~ h3",
    href: both("tel:130"),
    print: "#ravine h3 ~ h3",
  },
  {
    what: "number 134",
    es: "134 · Policía de Investigaciones (PDI)",
    en: "134 · Investigations police (PDI)",
    above: "#ravine h3 ~ h3",
    href: both("tel:134"),
    print: "#ravine h3 ~ h3",
  },
  {
    what: "number 137",
    es: "137 · Búsqueda y salvamento marítimo",
    en: "137 · Maritime search and rescue",
    above: "#ravine h3 ~ h3",
    href: both("tel:137"),
    print: "#ravine h3 ~ h3",
  },
  { what: "header number 131", es: "131 ambulancia (SAMU)", en: "131 ambulance (SAMU)", above: "#towns", href: both("tel:131"), print: "#towns" },
  { what: "header number 132", es: "132 Bomberos", en: "132 fire brigade", above: "#towns", href: both("tel:132"), print: "#towns" },
  { what: "header number 133", es: "133 Carabineros", en: "133 police (Carabineros)", above: "#towns", href: both("tel:133"), print: "#towns" },
  { what: "header number 130", es: "130 incendios forestales (CONAF)", en: "130 forest fires (CONAF)", above: "#towns", href: both("tel:130"), print: "#towns" },
  { what: "header number 134", es: "134 PDI", en: "134 investigations police (PDI)", above: "#towns", href: both("tel:134"), print: "#towns" },
  { what: "header number 137", es: "137 rescate marítimo", en: "137 sea rescue", above: "#towns", href: both("tel:137"), print: "#towns" },
  { what: "when the numbers were checked", es: "consultados el 29-12-2026", en: "checked 2026-12-29", above: "#towns", print: "#towns" },
  { what: "order is not danger", es: "no es un orden de peligro", en: "not an order of danger", above: "#town" },
  { what: "not checked elsewhere", es: "En los demás poblados: no comprobado.", en: "In the other towns: not checked.", above: "#town" },
];
