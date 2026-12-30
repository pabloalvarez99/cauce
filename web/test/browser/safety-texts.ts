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
}

const both = (url: string) => ({ es: url, en: url });

export const SAFETY: Safety[] = [
  // A block away from every line must not read as out of reach.
  ...(["near", "close"] as const).map((town) => ({
    what: `no line is not safety, beside the map of a ${town} town`,
    es: "Que no salga una línea no significa estar a salvo.",
    en: "You may still be in danger where the map shows no line.",
    above: "#town-map",
    town,
  })),
  {
    what: "what it does not do",
    es: "Solo eventos pasados. Esto no es un aviso de peligro.",
    en: "Past events only. This is not a hazard warning.",
    above: "#event",
  },
  {
    what: "who to follow",
    es: "En una emergencia sigue a SENAPRED",
    en: "In an emergency follow SENAPRED (Chile's disaster agency)",
    above: "#event",
    href: both("https://senapred.cl/"),
  },
  {
    what: "not for large rivers, at the top",
    es: "Este mapa no sirve para decidir si sales o te quedas, en ningún cauce. En ríos grandes además falla: ver Licantén.",
    en: "This map cannot help you decide whether to leave or stay, at any watercourse. On big rivers it also fails: see Licantén.",
    above: "#towns",
    href: both("#licanten"),
  },
  {
    what: "not validated",
    es: "El cálculo se quedó cuatro veces corto. Fue en Licantén, en junio de 2023. Calculó como máximo 1.241 metros cúbicos por segundo. Se registraron al menos 5.300. No sirve para decidir en ríos grandes.",
    en: "The computation fell four times short. It was in Licantén, June 2023. It computed a peak of 1,241 cubic metres per second. At least 5,300 were recorded. It is no good for deciding on large rivers.",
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
    es: "Lo calculamos tres veces. Con la mitad, con esa estimación y con una vez y media.",
    en: "We computed it three times. With half, with that estimate and with one and a half.",
    above: "#chart",
    when: "water",
  },
  {
    what: "a simpler method does better",
    es: "Un método más simple, mirar solo la altura, gana en 2 de 3 casos.",
    en: "A simpler method, looking only at height, wins in 2 of 3 cases.",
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
    es: "Puntos: el satélite no pudo mirar ahí. Puede que sí hubiera barro.",
    en: "Dots: the satellite could not look there. There may have been mud.",
    above: "#chart",
  },
  {
    what: "not reached is not safe",
    es: "Si el cálculo no llega a un lugar, el agua pudo llegar igual.",
    en: "If the computation misses a place, water may still have reached it.",
    above: "#places",
  },
  {
    what: "the channel is an example",
    es: "canal de prueba de 100 m, no es un lugar real",
    en: "a 100 m test channel, not a real place",
    above: "#dam",
  },
  {
    what: "the solver's recent error",
    es: "El motor de agua tuvo un error en las pendientes. Se corrigió. Chañaral se está calculando de nuevo.",
    en: "The water solver had an error on slopes. It was fixed. Chañaral is being computed again.",
    above: "#dam",
  },
  {
    what: "the channel does not prove a valley",
    es: "Acertar aquí no basta para confiar en un valle real",
    en: "Being right here is not enough to trust a real valley",
    above: "#dam",
  },
  { what: "a debris flow needs no rain here (first screen)", es: "Un aluvión puede bajar aunque aquí no haya caído ni una gota, o ya haya parado.", en: "A debris flow can come down even if not one drop has fallen here, or the rain has stopped.", above: "#towns-title" },
  { what: "a debris flow needs no rain here", es: "Puede bajar un aluvión aunque donde estás no haya caído ni una gota, o ya haya parado: el agua puede venir de arriba. En enero de 2017 llegaron flujos a Paipote. En los valles se había medido muy poca lluvia. En marzo de 2015 llovió fuerte en Taltal el día 25. El barro siguió bajando todo el día 26.", en: "A debris flow can come even if not one drop has fallen where you are, or the rain has stopped: water can come from higher up. In January 2017 flows reached Paipote. Very little rain had been measured in the valleys. In March 2015 it rained hard in Taltal on the 25th. Mud kept coming down all through the 26th.", above: "#ravine ul" },
  { what: "it can come at night", es: "Puede llegar de noche o de madrugada. En marzo de 2015 la quebrada Paipote empezó a inundar de madrugada. Fue entre las 4 y las 5. En Taltal, el día 26, bajaba barro a las 2 de la mañana.", en: "It can come at night or before dawn. In March 2015 the Paipote ravine began flooding before dawn. That was between 4 and 5. In Taltal, mud was coming down at 2 a.m. on the 26th.", above: "#ravine ul" },
  { what: "whose reading that is", es: "Esto lo leímos en informes de SERNAGEOMIN y en trabajos de congreso.", en: "We read this in SERNAGEOMIN reports and in conference papers.", above: "#ravine ul" },
  { what: "it can come again", es: "Puede venir más de una vez: no vuelvas porque bajó. SENAPRED dice: «Aléjate de la zona afectada por el aluvión, podrían generarse otros en la cercanía.» También: «Vuelve a tu hogar cuando las autoridades indiquen que es seguro hacerlo.»", en: "It can come more than once: do not go back because it dropped. SENAPRED says, in our translation: \"Move away from the area hit by the debris flow, others could form nearby.\" Also: \"Go back home when the authorities say it is safe to do so.\"", above: "#ravine ul" },
  { what: "do not know the meeting point", es: "Si tienes que salir y no conoces un Punto de Encuentro para aluviones, o no puedes llegar a él, no esperes: aléjate ya de ríos, esteros y quebradas, y de las calles por donde baje agua o barro.", en: "If you have to leave and do not know of a Meeting Point for mudflows, or cannot get to it, do not wait: move away now from rivers, streams and ravines, and from streets where water or mud is coming down.", above: "#ravine-source" },
  { what: "do not know the meeting point (town)", es: "Si tienes que salir y no conoces un Punto de Encuentro para aluviones, o no puedes llegar a él, no esperes: aléjate ya de ríos, esteros y quebradas, y de las calles por donde baje agua o barro.", en: "If you have to leave and do not know of a Meeting Point for mudflows, or cannot get to it, do not wait: move away now from rivers, streams and ravines, and from streets where water or mud is coming down.", above: "#print-first", town: "near" },
  { what: "do not cross, whoever you are", es: "No cruces ríos, esteros ni quebradas, ni calles con agua, barro o escombros, aunque ya no se muevan: ni a pie ni en auto, ni siquiera para llegar a un Punto de Encuentro. Si vas manejando, aléjate del lugar.", en: "Do not cross rivers, streams or ravines, or streets with water, mud or debris, even if it has stopped moving: not on foot, not by car, not even to reach a Meeting Point. If you are driving, move away from the place.", above: "#ravine-source" },
  { what: "do not cross, whoever you are (town)", es: "No cruces ríos, esteros ni quebradas, ni calles con agua, barro o escombros, aunque ya no se muevan: ni a pie ni en auto, ni siquiera para llegar a un Punto de Encuentro. Si vas manejando, aléjate del lugar.", en: "Do not cross rivers, streams or ravines, or streets with water, mud or debris, even if it has stopped moving: not on foot, not by car, not even to reach a Meeting Point. If you are driving, move away from the place.", above: "#print-first", town: "near" },
  { what: "go up if it is coming (town)", es: "Si el aluvión se está acercando y no puedes evacuar hacia un Punto de Encuentro, evacua hacia zonas superiores de casas, techos, edificios u otra estructura.", en: "If the mudslide is approaching and you cannot evacuate to a Meeting Point, evacuate to higher areas—such as rooftops, upper floors, or sturdy elevated structures.", above: "#print-first", town: "near" },
  { what: "when to go back (town)", es: "Vuelve a tu hogar cuando las autoridades indiquen que es seguro hacerlo.", en: "Return to your home only when authorities declare it safe to do so.", above: "#print-first", town: "near" },
  { what: "not the tsunami points", es: "Un Punto de Encuentro de tsunami no es para aluviones.", en: "A tsunami Meeting Point is not for mudflows.", above: "#ravine-source" },
  { what: "not the tsunami points (town)", es: "Un Punto de Encuentro de tsunami no es para aluviones.", en: "A tsunami Meeting Point is not for mudflows.", above: "#print-first", town: "near" },
  { what: "not on a bridge", es: "No te quedes en un puente ni en un badén.", en: "Do not stay on a bridge or at a ford.", above: "#ravine-source" },
  { what: "not on a bridge (town)", es: "No te quedes en un puente ni en un badén.", en: "Do not stay on a bridge or at a ford.", above: "#print-first", town: "near" },
  { what: "still able to leave", es: "Si todavía puedes salir", en: "If you can still leave", above: "#ravine-source" },
  { what: "only if cut off", es: "Si se acerca y ya no alcanzas a alejarte, sube ya a algo firme. No esperes a que te corte el paso", en: "If it approaches and you cannot get away, go up now, onto something solid. Do not wait for it to cut your way", above: "#ravine-source" },
  { what: "downstream too", es: "Vale también aguas abajo, junto a ríos y esteros.", en: "It also applies downstream, next to rivers and streams.", above: "#ravine-source" },
  { what: "still able to leave (town)", es: "Si todavía puedes salir", en: "If you can still leave", above: "#print-first", town: "near" },
  { what: "only if cut off (town)", es: "Si se acerca y ya no alcanzas a alejarte, sube ya a algo firme. No esperes a que te corte el paso", en: "If it approaches and you cannot get away, go up now, onto something solid. Do not wait for it to cut your way", above: "#print-first", town: "near" },
  { what: "downstream too (town)", es: "Vale también aguas abajo, junto a ríos y esteros.", en: "It also applies downstream, next to rivers and streams.", above: "#print-first", town: "near" },
  { what: "the distance is not from your home", es: "Medimos desde un solo punto por manzana hasta el centro de un cuadro de 90 metros del mapa. El cauce puede pasar más cerca de tu casa. Esta distancia no mide el peligro.", en: "We measure from a single point per block to the centre of a 90-metre square of the map. The watercourse may pass closer to your home. This distance does not measure the danger.", above: "#print-first", town: "near" },
  { what: "a way to what to do for a place not listed", es: "Qué hacer ahora y teléfonos", en: "What to do now, and phone numbers", above: "#sheet", town: "near", href: both("#do") },
  {
    what: "way to the advice",
    es: "¿Qué hago si viene un aluvión?",
    en: "What do I do if a debris flow comes?",
    above: "#event",
    href: both("#do"),
  },
  {
    what: "stay informed",
    es: "Mantente informado sobre las condiciones de tiempo en www.meteochile.gob.cl y de alertas vigentes en www.senapred.cl",
    en: "Stay informed about weather forecasts and active alerts.",
    above: "#ravine ul",
  },
  { what: "weather office", es: "www.meteochile.gob.cl", en: "www.meteochile.gob.cl", above: "#ravine ul", href: both("https://www.meteochile.gob.cl") },
  { what: "alerts", es: "www.senapred.cl", en: "www.senapred.cl", above: "#ravine ul", href: both("https://www.senapred.cl") },
  {
    what: "whose advice it is",
    es: "Son consejos de SENAPRED",
    en: "This is SENAPRED's advice",
    above: "#ravine ul",
  },
  {
    what: "where the advice comes from",
    es: "Ver la página de SENAPRED sobre aluviones",
    en: "See SENAPRED's leaflet on mudflows",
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
   
  },
  {
    what: "not on the list is not safe",
    es: "La lista solo trae ciudades, pueblos y aldeas de Atacama. Las zonas rurales no están. ¿Tu lugar no aparece? Eso no significa que estés a salvo.",
    en: "The list only has cities, towns and villages of Atacama. Rural areas are not on it. Is your place missing? That does not mean you are safe.",
    above: "#sheet",
    town: "near",
   
  },
  {
    what: "a near town has a watercourse",
    es: "Cauce a 200 m o menos; puede haber obras o errores del mapa.",
    en: "A watercourse at 200 m or less; there may be works or map errors.",
    above: "#town-docs",
    town: "near",
   
  },
  {
    what: "a town of the second group has a watercourse",
    es: "Cauce entre 200 y 500 m; puede haber obras o errores del mapa.",
    en: "A watercourse between 200 and 500 m; there may be works or map errors.",
    above: "#town-docs",
    town: "close",
   
  },
  {
    what: "old maps may not be in force",
    es: "Pueden no servir hoy.",
    en: "They may no longer apply.",
    above: "#print",
    town: "near",
  },
  {
    what: "whose population figures",
    es: "datos del INE, censo 2024, adaptados. Licencia CC BY-SA 4.0",
    en: "INE data, census 2024, adapted. Licence CC BY-SA 4.0",
    above: "#dam",
    town: "near",
   
  },
  {
    what: "the line on the map is not water or danger",
    es: "Las líneas no son agua ni zona de peligro.",
    en: "The lines are not water or a danger zone.",
    above: "#town-docs",
    town: "near",
   
  },
  {
    what: "number 131",
    es: "131 · Servicio de Atención Médico de Urgencias (SAMU)",
    en: "131 · Emergency medical service (SAMU)",
    above: "#ravine h3 ~ h3",
    href: both("tel:131"),
   
  },
  {
    what: "number 132",
    es: "132 · Bomberos",
    en: "132 · Fire brigade",
    above: "#ravine h3 ~ h3",
    href: both("tel:132"),
   
  },
  {
    what: "number 133",
    es: "133 · Fono Emergencias 133 de Carabineros de Chile",
    en: "133 · Carabineros (police) emergency line",
    above: "#ravine h3 ~ h3",
    href: both("tel:133"),
   
  },
  {
    what: "number 130",
    es: "130 · Número de emergencias de la Corporación Nacional Forestal (CONAF)",
    en: "130 · Forestry corporation (CONAF) emergency number",
    above: "#ravine h3 ~ h3",
    href: both("tel:130"),
   
  },
  {
    what: "number 134",
    es: "134 · Policía de Investigaciones (PDI)",
    en: "134 · Investigations police (PDI)",
    above: "#ravine h3 ~ h3",
    href: both("tel:134"),
   
  },
  {
    what: "number 137",
    es: "137 · Búsqueda y salvamento marítimo",
    en: "137 · Maritime search and rescue",
    above: "#ravine h3 ~ h3",
    href: both("tel:137"),
   
  },
  { what: "header number 131", es: "131 ambulancia (SAMU)", en: "131 ambulance (SAMU)", above: "#towns", href: both("tel:131") },
  { what: "header number 132", es: "132 Bomberos", en: "132 fire brigade", above: "#towns", href: both("tel:132") },
  { what: "header number 133", es: "133 Carabineros", en: "133 police (Carabineros)", above: "#towns", href: both("tel:133") },
  { what: "header number 130", es: "130 incendios forestales (CONAF)", en: "130 forest fires (CONAF)", above: "#towns", href: both("tel:130") },
  { what: "header number 134", es: "134 PDI", en: "134 investigations police (PDI)", above: "#towns", href: both("tel:134") },
  { what: "header number 137", es: "137 rescate marítimo", en: "137 sea rescue", above: "#towns", href: both("tel:137") },
  { what: "when the numbers were checked", es: "consultados el 29-12-2026", en: "checked 2026-12-29", above: "#towns" },
  { what: "what to do if a number fails", es: "Si un número no contesta o pudo cambiar, llama al 132 o al 133.", en: "If a number does not answer or may have changed, call 132 or 133.", above: "#towns" },
  { what: "order is not danger", es: "No va de más a menos peligro.", en: "It does not go from more to less danger.", above: "#town" },
  { what: "the comparison was not checked on the ground", es: "Nadie lo revisó en terreno.", en: "Nobody checked it on the ground.", above: "#town" },
  { what: "computed, not checked on the ground (near)", es: "Lo nuestro es calculado, no comprobado en terreno.", en: "Ours is computed, not checked on the ground.", above: "#town-docs", town: "near" },
  { what: "our line may be wrong (near)", es: "La línea punteada y más delgada es la línea calculada: calculado, puede fallar.", en: "The thinner dotted line is the computed line: computed, it may be wrong.", above: "#town-docs", town: "near" },
  { what: "the official map is a reference (near)", es: "Ese mapa es solo referencial: un cauce puede faltar o estar corrido.", en: "That map is for reference only: a watercourse may be missing or shifted.", above: "#town-docs", town: "near" },
  { what: "unmapped watercourses (near)", es: "Puede haber cauces que ningún mapa muestra.", en: "There may be watercourses that no map shows.", above: "#town-docs", town: "near" },
  { what: "computed, not checked on the ground (close)", es: "Lo nuestro es calculado, no comprobado en terreno.", en: "Ours is computed, not checked on the ground.", above: "#town-docs", town: "close" },
  { what: "our line may be wrong (close)", es: "La línea punteada y más delgada es la línea calculada: calculado, puede fallar.", en: "The thinner dotted line is the computed line: computed, it may be wrong.", above: "#town-docs", town: "close" },
  { what: "the official map is a reference (close)", es: "Ese mapa es solo referencial: un cauce puede faltar o estar corrido.", en: "That map is for reference only: a watercourse may be missing or shifted.", above: "#town-docs", town: "close" },
  { what: "unmapped watercourses (close)", es: "Puede haber cauces que ningún mapa muestra.", en: "There may be watercourses that no map shows.", above: "#town-docs", town: "close" },
  { what: "how many are missing (near)", es: "Se nos escaparon:", en: "We missed:", above: "#town-docs", town: "near" },
  { what: "drawn and not official (near)", es: "no están en ese mapa:", en: "are not on that map:", above: "#town-docs", town: "near" },
  { what: "an empty official map is not an empty place", es: "A 500 m o menos de las manzanas, el mapa oficial no dibuja cauces. Eso no significa que no haya.", en: "The official map draws no watercourse within 500 m of the blocks. That does not mean there is none.", above: "#town-docs", town: "close" },
  { what: "drawn and not official (close)", es: "no están en ese mapa:", en: "are not on that map:", above: "#town-docs", town: "close" },
  { what: "how far the count reaches (near)", es: "500 m o menos de las manzanas", en: "within 500 m of the blocks", above: "#town-docs", town: "near" },
  { what: "how far the count reaches (close)", es: "500 m o menos de las manzanas", en: "within 500 m of the blocks", above: "#town-docs", town: "close" },
  { what: "which layer the nearest line is from (near)", es: "de las manzanas.", en: "from the blocks.", above: "#town-docs", town: "near" },
  { what: "which layer the nearest line is from (close)", es: "de las manzanas.", en: "from the blocks.", above: "#town-docs", town: "close" },
  { what: "the line may be shifted (near)", es: "La línea puede estar corrida; en lo que revisamos, hasta unos 280 metros.", en: "The line may be off; where we checked, by up to 280 metres.", above: "#town-docs", town: "near" },
  { what: "the line may be shifted (close)", es: "La línea puede estar corrida; en lo que revisamos, hasta unos 280 metros.", en: "The line may be off; where we checked, by up to 280 metres.", above: "#town-docs", town: "close" },
];

/** The sheet for the door: what must be on the paper of every town, in this order. */
export const POSTER: { what: string; es: string; en: string; official?: { es: string; en: string }; none?: { es: string; en: string } }[] = [
  { what: "where the watercourse is", es: "El cauce más cercano que encontramos está a", en: "The nearest watercourse we found is",
    none: { es: "No encontramos un cauce a 500 m o menos de las manzanas. Eso no significa que estés a salvo.", en: "We found no watercourse within 500 m of the blocks. That does not mean you are safe." } },
  { what: "what the lines are", es: "Punteada: calculada, puede fallar.", en: "Dotted: computed, may be wrong.",
    // Antofagasta has no lines of ours: the sheet says the one line there is official.
    official: { es: "Línea llena: mapa oficial. Cuadritos", en: "Solid line: official map. Squares" } },
  { what: "not the tsunami points (door)", es: "Un Punto de Encuentro de tsunami no es para aluviones.", en: "A tsunami Meeting Point is not for mudflows." },
  { what: "meeting points", es: "Si debes evacuar, hazlo hacia lugares que la autoridad haya definido como Puntos de Encuentro. Si no existen, aléjate del curso de ríos, esteros y quebradas.", en: "If you must evacuate, do so to places designated by authorities as Meeting Points. If none are indicated, move away from river courses, streams, and ravines." },
  { what: "do not know the meeting point (door)", es: "Si tienes que salir y no conoces un Punto de Encuentro para aluviones, o no puedes llegar a él, no esperes: aléjate ya de ríos, esteros y quebradas, y de las calles por donde baje agua o barro.", en: "If you have to leave and do not know of a Meeting Point for mudflows, or cannot get to it, do not wait: move away now from rivers, streams and ravines, and from streets where water or mud is coming down." },
  { what: "do not cross, whoever you are (door)", es: "No cruces ríos, esteros ni quebradas, ni calles con agua, barro o escombros, aunque ya no se muevan: ni a pie ni en auto, ni siquiera para llegar a un Punto de Encuentro. Si vas manejando, aléjate del lugar.", en: "Do not cross rivers, streams or ravines, or streets with water, mud or debris, even if it has stopped moving: not on foot, not by car, not even to reach a Meeting Point. If you are driving, move away from the place." },
  { what: "not back because it dropped (door)", es: "Puede venir más de una vez: aléjate de la zona afectada. No vuelvas porque bajó, ni a buscar a alguien.", en: "It can come more than once: move away from the affected area. Do not go back because it went down, not even to look for someone." },
  { what: "when to go back (door)", es: "Vuelve a tu hogar cuando las autoridades indiquen que es seguro hacerlo.", en: "Return to your home only when authorities declare it safe to do so." },
  { what: "still able to leave (door)", es: "Si todavía puedes salir", en: "If you can still leave" },
  { what: "only if cut off (door)", es: "Si se acerca y ya no alcanzas a alejarte, sube ya a algo firme. No esperes a que te corte el paso", en: "If it approaches and you cannot get away, go up now, onto something solid. Do not wait for it to cut your way" },
  { what: "downstream too (door)", es: "Vale también aguas abajo, junto a ríos y esteros.", en: "It also applies downstream, next to rivers and streams." },
  { what: "the distance is not from your home (door)", es: "Medimos desde un solo punto por manzana hasta el centro de un cuadro de 90 metros del mapa. El cauce puede pasar más cerca de tu casa. Esta distancia no mide el peligro.", en: "We measure from a single point per block to the centre of a 90-metre square of the map. The watercourse may pass closer to your home. This distance does not measure the danger." },
  { what: "go up if you cannot leave", es: "Si el aluvión se está acercando y no puedes evacuar hacia un Punto de Encuentro, evacua hacia zonas superiores de casas, techos, edificios u otra estructura.", en: "If the mudslide is approaching and you cannot evacuate to a Meeting Point, evacuate to higher areas—such as rooftops, upper floors, or sturdy elevated structures." },
  { what: "not on a bridge (door)", es: "No te quedes en un puente ni en un badén.", en: "Do not stay on a bridge or at a ford." },
  { what: "whose advice", es: "Lo que va entre comillas es de SENAPRED:", en: "What is in quotation marks is SENAPRED's:" },
  { what: "the line may be shifted", es: "La línea puede estar corrida; en lo que revisamos, hasta unos 280 metros.", en: "The line may be off; where we checked, by up to 280 metres." },
  { what: "ambulance", es: "131ambulancia (SAMU)", en: "131ambulance (SAMU)" },
  { what: "firefighters", es: "132Bomberos", en: "132fire brigade" },
  { what: "police", es: "133Carabineros", en: "133police (Carabineros)" },
  { what: "when the numbers were checked", es: "consultados el 29-12-2026", en: "checked 2026-12-29" },
  { what: "not a warning, not checked, not safe", es: "No es un aviso ni una zona de peligro. Nadie lo revisó en terreno. Pueden faltar cauces. Que no salga una línea no significa estar a salvo.", en: "This is not a warning or a danger zone. Nobody checked it on site. Watercourses may be missing. You may still be in danger where the map shows no line." },
  { what: "who to follow", es: "En una emergencia sigue a SENAPRED", en: "In an emergency follow SENAPRED" },
];
