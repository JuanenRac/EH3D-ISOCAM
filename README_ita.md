<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-ISOCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-ISOCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Fresatura di isolamento del rame da un livello Gerber: offset esatti, più passate e controllo degli spazi

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA601.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.4-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-isocam`) con 672 test che girano su un computer: traccia i percorsi di una o più frese attorno al rame di un livello Gerber, rimuove il rame residuo, sceglie il verso, i punti di partenza e l'ordine dei tagli, legge e scrive file di foratura e contorni della scheda, dispone la scheda per le due facce e per un pannello, controlla le regole di progetto e scrive G-code o HP-GL. Ha una finestra (compilata con `--features gui`) che apre un livello, un file di foratura, un contorno, un livello maschera e una tabella di punti di riferimento, capovolge la scheda e la ripete su un pannello, disegna il rame, i fori, il contorno e i percorsi e scrive gli stessi file della riga di comando, ma che non è ancora stata vista su uno schermo; non è stato provato su una macchina e non è stato verificato con una raccolta di file reali.

---

> **Stato di sicurezza:** questo programma non controlla alcuna macchina e non è un sistema di sicurezza. Ciò che produce deve essere controllato da una persona prima di eseguire qualsiasi cosa su una macchina; nulla di questo ha girato su hardware reale.


## 📋 In breve

| | |
|---|---|
| Versione | `0.2.4` |
| Maturità | Impalcatura |
| Test | 672 |
| Stack tecnologico | Rust |
| Su hardware reale | Non provato: nulla di questo ha girato su una macchina |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Nucleo | 🟡 | traccia i percorsi di una o più frese attorno al rame di un livello Gerber, rimuove il rame residuo, sceglie il verso, i punti di partenza e l'ordine dei tagli, segnala le fessure troppo strette per l'utensile e scrive G-code o HP-GL; provato su un computer con input normali e danneggiati, non con una raccolta di file reali. |
| File e disposizione | 🟡 | legge e scrive file di foratura e contorni della scheda, dispone la scheda per le due facce e per un pannello, aggiunge fori di allineamento e controlla le regole di progetto con la posizione di ogni rilievo; provato su un computer, non con file scritti da altri programmi né su una macchina. |
| Isolamento forzato, correzione, maschera | 🟡 | percorsi forzati negli spazi in cui l'utensile non entra, percorsi più leggeri, scala e correzione con punti di riferimento, aperture della maschera di saldatura, unità e anteprima delle passate; provato su un computer con livelli generati e input danneggiati, mai con schede vere né su una macchina, e la correzione non è stata confrontata con misure reali di una telecamera. |
| Riga di comando | 🟡 | `eh3d-isocam` esegue le stesse funzioni della libreria e stampa il risultato; ogni errore torna come messaggio e codice di uscita diverso da zero. |
| Test | 🟡 | 672 test passano (`cargo test`), con casi normali, casi limite e input danneggiati. Includono una simulazione a seme fisso di una macchina Bungard con la corsa del suo piano, con guasti iniettati e ripristino. |
| Sicurezza | 🟡 | Rust sicuro e semplice (`forbid(unsafe_code)`): nulla va in panico con i file ricevuti e un valore errato è un errore con il suo motivo; nessuna revisione indipendente. |
| Finestra | 🟠 | Scritta (egui, `--features gui`): aprire o trascinare un livello, zoom e spostamento, modificare i parametri principali, esportare; la sua logica è testata e il programma di una versione la disegna in un'immagine (`--shot`), ma nessuno l'ha ancora usata su uno schermo. |
| Hardware reale | 🔴 | Non provato: nulla di questo è stato eseguito su una macchina. |
| Documentazione | 🟡 | README in otto lingue, il changelog e le due immagini disegnate da `docs/`. |

## 🎯 Panoramica

* **Il rame su una griglia** (`bitmap`): pad (tondi, rettangolari, ovali), piste e regioni sono disegnati su celle della dimensione scelta; piste e pad sovrapposti sono un unico pezzo perché una griglia non ha sovrapposizioni, quindi non serve alcun caso speciale; una griglia che non starebbe in memoria è rifiutata.
* **La distanza esatta** (`eh3d-raster`): la distanza di ogni cella dal rame più vicino è calcolata esattamente (e provata contro la forza bruta) e il percorso di una passata è la linea dove vale il raggio dell'utensile, tracciata come poligonali chiuse e alleggerita con una tolleranza di mezza cella; le passate successive vanno una passata laterale più lontano ciascuna.
* **Ciò che l'utensile non può fare** (`isolate`): dove due pezzi di rame separati sono più vicini della larghezza dell'utensile nessun percorso può passare tra loro: `check` elenca quei punti e `isolate` non scrive il G-code finché non li si guarda (o `--force`). Il G-code (`src/gcode.rs`) solleva l'utensile tra i percorsi, scende alla profondità scelta e taglia poi il percorso più vicino.
* **Un livello che non è stato letto per intero non viene isolato** (`isolate`): se il lettore del livello ha trovato errori o dubbi (il file può essere troncato o in altre unità) o un file di foratura lascia fuori fori o asole, `isolate` rifiuta di scrivere e dice perché; `--force` scrive comunque, come per il rame che non viene disegnato. La finestra rifiuta allo stesso modo e scrive solo se la casella per scrivere comunque è spuntata.
* **HP-GL per le macchine Bungard** (`src/hpgl.rs`): con un file di uscita che termina in `.plt` le passate sono scritte come file di tracciato HP-GL a 40 unità al millimetro, una penna per passata, ciò che legge il programma di fresatura delle macchine Bungard.
* **Più utensili e rame residuo** (`isolate`): un piano ha fino a quattro utensili, taglia per primo il più largo; dove un utensile più largo ha già tagliato lungo un percorso di uno più fine, quel tratto viene omesso (il resto resta come tratti aperti), e anelli di un utensile più largo, ciascuno sovrapposto al precedente, possono ripulire il rame rimasto oltre le passate; il G-code si ferma per il cambio utensile quando cambia la larghezza dell'utensile. Con `around_pads_min_mm` maggiore di 0, gli utensili più larghi tagliano solo gli anelli attorno ai pad larghi almeno così e l'utensile più sottile fa il resto (piste e pad piccoli).
* **Verso, partenza e ordine** (`order`): i percorsi sono tracciati con il rame alla destra dell'utensile (fresatura concorde con un mandrino che gira in senso orario); le impostazioni possono invertirlo (discorde), imporre orario o antiorario, far iniziare ogni percorso chiuso nel punto più vicino, nel punto più basso o dove è stato tracciato, fissare il punto da cui parte l'utensile e mettere i percorsi nell'ordine del tracciamento, il più vicino per primo o accorciato ancora girando tratti dell'ordine; `info` mostra quanti percorsi vanno in ogni verso e lo spostamento a vuoto.
* **Fori e contorno della scheda** (`src/drill.rs`): i file di foratura sono letti (quelli Bungard in millesimi di pollice con il lettore dei formati Bungard, quelli metrici con il lettore della suite) e scritti in millesimi interi; un contorno è letto da un livello Gerber di contorno, un disegno DXF o un file di tracciamento HP-GL, i tratti disegnati uno a uno vengono uniti, e il percorso dell'utensile attorno alla scheda e dentro i suoi ritagli è scritto come HP-GL o come file Excellon di fresatura. Un file di foratura con utensili numerati oltre 255 li rinumera con numeri liberi, con un avviso, così due utensili non diventano mai uno. Con `--excellon-format 2.4` (o `excellon_format = 2.4`) le coordinate di un file di foratura si leggono e si scrivono con due cifre prima della virgola e quattro dopo (`X012340` è 1,2340 in), con gli zeri come dice l'intestazione; un file che dichiara il proprio formato lo mantiene. Il file Excellon di fresatura di `route` si scrive nello stesso formato.
* **Due facce, pannelli e fori di allineamento** (`transform`): il livello, i fori e il contorno vengono ribaltati, ruotati a quarti di giro e ripetuti su un pannello insieme; i fori di allineamento sono messi fuori dalla scheda dove la scheda ribaltata li ritrova (un terzo sull'asse la distingue dalla stessa scheda ruotata di mezzo giro).
* **Regole di progetto** (`drc`): rame più stretto della regola, pezzi di rame più vicini della regola o della larghezza dell'utensile, e fori con meno rame intorno della regola, ciascuno con la sua posizione in millimetri.
* **Un file di impostazioni** (`src/config.rs`): ogni valore regolabile è un'impostazione con un valore predefinito, letta da un file `chiave = valore` (`examples/isocam.cfg`) o data con lo stesso nome come opzione della riga di comando.
* **Isolamento forzato** (`forced`): con `forced_isolation = yes` viene tracciato anche un percorso a metà di ogni spazio in cui l'utensile più fine non entra, purché lo spazio non sia più stretto di `forced_min_gap_mm`; ogni punto è segnalato con le sue coordinate e il suo spazio, e gli spazi più stretti sono elencati e lasciati stare. È disattivato per impostazione predefinita: allora quei punti sono solo segnalati.
* **Zone problematiche, tolleranza e distanza di allineamento** (`problems`, `src/config.rs`): `check` elenca anche, come avvisi che non fermano nulla, gli angoli interni più acuti di `problem_corner_angle_deg` (un utensile tondo lascia rame nella punta di una tacca; 60 gradi di default, 0 lo disattiva) e le piste che passano tra due pad più vicini ad esse di `problem_track_gap_factor` volte l'utensile (1,5 di default, 0 lo disattiva); entrambi i criteri sono impostazioni, non fissati nel codice. `conflict_tolerance_mm` (0 di default: nessuno spazio viene accettato) accetta gli spazi più stretti dell'utensile al massimo di quella quantità, in `check` e in `isolate`. La distanza dei fori di allineamento dalla scheda è `alignment_margin_mm` (5 mm di default; altri programmi di questo tipo li mettono a 10 mm, cioè `alignment_margin_mm = 10`).
* **Ponti, reti, schemi di fori e svuotamento di aree** (`src/drill.rs`, `isolate`, `transform`, `problems`, `legacy`): `route` può lasciare ponti che trattengono la scheda nella lastra (`tab_count` per ogni percorso chiuso, 0 per impostazione predefinita; `tab_width_mm` di materiale che resta; `tab_min_length_mm` tra i ponti): il taglio si ferma mezza larghezza di ponte e mezzo diametro di utensile prima del centro di ogni ponte. `isolate --net X,Y` isola solo la rete che contiene un punto, con l'utensile `net_tool_mm`. `rubout-area OUT --area X0,Y0,X1,Y1` scrive linee parallele dell'utensile `rubout_lines_tool_mm` (direzione `rubout_lines_direction`) che svuotano un'area. I fori di allineamento possono essere 2, 3 o 6, fuori dalla scheda o, con `alignment_pattern = special`, in uno schema attorno al suo centro (`alignment_special_a_mm` di distanza per la coppia, `alignment_special_b_mm` per gli altri quattro). Con una tolleranza sui conflitti, `check` e `isolate` avvisano delle piste e dei pad rettangolari più sottili del doppio della tolleranza più `tolerance_warning_margin_mm`. La stima del formato di un livello Gerber vecchio stile usa ora le unità dichiarate dal file e la dimensione della scheda, e un elenco di aperture può dare i due lati in una cella (`60x40`).
* **Tolleranza solo per i pad, riempimento per contorni, tipo di file, DXF e penne del plotter** (`tolerance`, `fill`, `src/filetype.rs`, `src/dxf.rs`, `src/hpgl.rs`): `conflict_tolerance_scope = pads` (`all` per default, come prima) riserva la tolleranza di conflitto agli spazi che hanno un pad accanto, e l'avviso di rame sottile guarda allora solo i pad. `rubout-area OUT [LIVELLO.gtl] --contour FILE` (oppure `--area`) riempie i percorsi chiusi di un file, pari-dispari così che un percorso interno sia un foro, con linee avanti e indietro di `rubout_lines_tool_mm`; con un livello le linee sono tagliate al rame: tutto l'utensile sul rame più `rubout_fill_margin_mm`. Un livello che in realtà è un file Excellon, HP-GL o DXF (o un file di foratura che è un livello Gerber) viene rifiutato per nome, e `kind FILE...` dice cos'è ogni file. `isolate` e `rubout-area` scrivono un disegno DXF per un nome in `.dxf`. `drills INGRESSO USCITA.plt` traccia i fori con una penna per punta (`hpgl_pen_map = 1:2, 3:1`; le punte non elencate prendono le penne libere più basse), e `hpgl_pen_speed_cm_s` (0 = quella della macchina, predefinito) scrive la velocità della penna in ogni tracciato. `hpgl_isocam_style` (attivo) scrive il tracciato come il programma originale: un `PA` per ogni punto e righe di circa 75 colonne terminate da CR LF; disattivato scrive la forma compatta.
* **Schede a doppia faccia e file di foratura semplice** (`src/hpgl.rs`, `src/drill.rs`, `src/filetype.rs`): `hpgl_shift_negative = no` mantiene nel tracciato le coordinate della scheda (anche quelle negative), così tracciato e file di foratura condividono l'origine; `isolate` con `plot_outline = yes` e `--outline FILE` mette per primo nel tracciato il taglio attorno al contorno (con l'utensile di `route_tool_mm`), sulla penna `hpgl_outline_pen`, con l'isolamento sulla penna `hpgl_isolation_pen`. `--mirror vertical` rovescia i fori rispetto al centro del contorno. `ncd_isocam_style = yes` scrive un file di foratura come i programmi Bungard (`M48` e `%`, utensili solo col numero, coordinata ripetuta omessa, CR LF, `M00`) e `ncd_digits` riempie le coordinate con zeri davanti. Un file di foratura senza riga `M48` è riconosciuto come Excellon. Quando i tracciati vengono spostati, `hpgl_margin_mm` fissa lo spostamento comune del tracciato di isolamento e di quello dei fori di una scheda, così restano allineati. `spindle_wait_s` scrive un'attesa (`G4`) dopo ogni avvio del mandrino nel G-code.
* **Percorsi più leggeri, scala e correzione** (`optimize`, `fiducial`): le punte sono tolte e i punti su una retta (entro `optimize_tolerance_mm`) diventano un solo movimento, attivo per impostazione predefinita (0,01 mm e 0,02 mm; con 0 si disattiva); il lavoro può essere scalato rispetto al centro della scheda, e coppie di punti di riferimento relative a quel centro (dove un segno dovrebbe essere e dove è stato misurato) danno una similitudine (due coppie) o un adattamento affine (tre o più, minimi quadrati) applicato a ogni percorso e a ogni foro; viene rifiutato se la scala è lontana da 1 o un segno non si adatta.
* **Maschera di saldatura** (`mask`): le aperture sono scritte come livello Gerber, dal livello maschera del progetto o dai pad del rame, ciascuna ingrandita di `mask_margin_mm`; le piste restano coperte. Senza livello maschera si apre ogni forma di ogni flash (macro, aperture a blocco e copie di uno step and repeat), e `mask` rifiuta un livello con qualcosa che non è disegnato salvo con `--force`.
* **Unità e anteprima** (`eh3d-raster`, `src/preview.rs`): una lunghezza può portare `mm`, `mil` o `in`, il G-code può essere scritto in pollici, e `preview` disegna le passate sul rame come disegno SVG o come testo.
* **Livelli Gerber vecchio stile** (`legacy`): un livello senza istruzione di formato (RS-274D, come lo scrivono molti programmi più vecchi) viene letto quando si indica il suo elenco di aperture (`--apertures`, un codice D e la sua dimensione per riga) insieme al suo formato (`--gerber-format 2.3`, `--gerber-zeros`, `--gerber-units`); viene riscritto come Gerber esteso e passa dal lettore normale. Provato con livelli scritti a mano, non con file di altri programmi.
* **Lettura e avvisi per codice (riga di comando):** i file sono letti con un limite di dimensione (`--max-bytes N` o `max_input_mb`, 64 MiB di default) e il testo non UTF-8 viene letto come Latin-1 con un avviso (`input-not-utf8`); gli avvisi del lettore Gerber sono mostrati con il loro codice stabile e `--hide CODE[,CODE]` omette quei codici. La nota sui percorsi alleggeriti e quella sui ponti del taglio compaiono solo quando hanno cambiato qualcosa. `arc_tolerance_mm` stabilisce con quale precisione si seguono gli archi di un livello. `min_tool_mm` (0,02 di default) stabilisce l'utensile più sottile che può avere un'impostazione di utensile, e uno più sottile viene rifiutato con il nome dell'impostazione; `rapid_mm_min` (0 di default, nessuna stima) è la velocità dei movimenti rapidi, con cui `info` aggiunge una stima del tempo del lavoro (taglio, discesa, spostamenti; l'attesa del mandrino e i cambi utensile a mano non sono contati). `hpgl_units_per_mm` (40 di default, da 10 a 1000) imposta le unità di un file di tracciato per millimetro; il controllo dell'intervallo di 32767 unità lo segue (327 mm con 100).
* **Il rame è lo strato come viene composto:** tutte le copie di uno step and repeat sono disegnate, la polarità chiara toglie rame, le aperture a blocco sono poste a ogni flash e le aperture conservano fori e angoli (la composizione è quella di EH3D-GERBERVIEWER). `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) e `compose_max_cuts` (100000) sono impostazioni; ciò che non si può comporre (un limite superato, un contorno di più di 20000 angoli da ritagliare, `compose_layers = no`) è elencato come non disegnato, e allora `isolate` e `rubout-area` con uno strato non scrivono nulla senza `--force`. `silk` incide intorno al foro di una regione, non lungo la fessura che lo unisce al contorno. Una `mask` ricavata dal rame prende i pad come vengono impressi, senza composizione. Un pad che resta con un foro o con angoli conta come regione, quindi `around_pads_min_mm` non lo considera un pad. Un grande piano di rame con molte aree liberate rende più lento il disegno della griglia.
* **Di un pannello non si perde nulla senza dirlo:** un contorno con step and repeat, apertura a blocco, trasformazione dell'immagine o coordinate di vecchio tipo viene collocato prima di calcolare il taglio; uno disegnato con polarità chiara, o con una parte che non si può collocare, è rifiutato. Le forme stampate di un contorno sono contate e dette, e `silk` rifiuta un livello non disegnato come dice il suo file salvo con `--force`. Un contorno Gerber con errori, forse troncato o in altre unità, ferma `route` e tutto ciò che se ne ricava, salvo con `--force`.
* **Utensili dal magazzino** (`src/crib.rs`): `--crib FILE` (o `crib_file`) legge la tabella CSV che esporta `eh3d-tools`, e `--crib-fine N`, `--crib-coarse N` e `--crib-route N` ne prendono gli utensili con quei numeri: la larghezza con cui taglia una fresa, una fresa a V o un incisore a `depth_mm` diventa `fine_tool_mm` o `coarse_tool_mm` (una fresa a V taglia `2 * profondità * tan(angolo / 2) + crib_vbit_flat_mm` di larghezza, al massimo il suo diametro, arrotondata per difetto al decimillesimo di millimetro) e il diametro di una fresa diventa `route_tool_mm`; ogni sostituzione è segnalata sull'uscita degli errori, una punta da foratura, un laser o un ugello viene rifiutato, e un utensile troppo sottile per `min_tool_mm` viene rifiutato con il nome dell'impostazione. La tabella viene letta solo quando si sceglie un utensile.
* **Limiti della macchina** (`src/machine.rs`): `machine_profile` (`ccd-mtc`: 495 x 325 mm, `ccd2-mtc`: 325 x 270 mm) oppure `machine_x_mm` e `machine_y_mm` danno il piano, `machine_margin_mm` la distanza tenuta dai suoi bordi, `machine_max_depth_mm` e `machine_max_rpm` il taglio più profondo e il mandrino più veloce. Il G-code viene percorso movimento per movimento prima di essere salvato e rifiutato con la sua riga quando un movimento esce dal piano, scende troppo o fa girare il mandrino troppo in fretta (`--force` lo scrive comunque e dice perché); una profondità o una velocità del lavoro oltre i limiti viene rifiutata alla lettura delle impostazioni. Tutto è disattivato di default. Anche un disegno DXF di `isolate` e `silk` viene controllato rispetto al piano.
* **Ciò che non si può giudicare viene fermato:** un programma con una parte illeggibile, un comando `$`, un codice che sposta l'origine (`G92`, `G28`, `G53`, `G10`) o blocchi dopo la fine non supera i limiti; un mandrino avviato troppo veloce viene trovato anche senza movimenti a quella velocità, e la prova a vuoto dice quando il programma si ferma (`M0`, `M1`) con il mandrino acceso.
* **Una prova a vuoto di un programma** (`src/simulate.rs`): `eh3d-isocam simulate PROGRAMMA.nc` percorre qualsiasi programma G-code movimento per movimento e stampa la sua lunghezza, il percorso coperto, il taglio più profondo e il tempo (taglio all'avanzamento, discesa all'avanzamento di affondo, rapidi a `rapid_mm_min`, attese `G4`), ed elenca con le loro righe un rapido che entra nel materiale, un taglio con il mandrino fermo o senza avanzamento, un programma che non finisce e i limiti della macchina che infrange; qualsiasi rilievo dà il codice di uscita 2. Il rapporto è nelle otto lingue.
* **Passate di profondità e mappa delle altezze** (`src/heightmap.rs`): `depth_step_mm` ritaglia ogni percorso a ogni profondità (uno chiuso rifà il giro, uno aperto viene tagliato al ritorno, senza sollevare), e `--height-map FILE` (`heightmap_file`) legge la mappa di EH3D-AUTOLEVEL in modo che la Z di ogni taglio sia la profondità sotto il piano in quel punto, con i movimenti divisi in pezzi di al più `heightmap_max_segment_mm`; una mappa con un punto mancante o un piano troppo lontano dall'essere piatto (`heightmap_max_range_mm`) viene rifiutata. Entrambe sono disattivate di default. Un percorso, o il punto dello zero in Z, fuori dall'area misurata della mappa viene rifiutato; `heightmap_extrapolate_edge = yes` vi prende l'altezza del bordo più vicino e lo segnala.
* **La profondità per una larghezza di pista** (`src/crib.rs`): `--crib-fine-width-mm W` calcola la profondità a cui la fresa a V o l'incisore del magazzino taglia una pista larga `W` e la usa come `depth_mm`; una larghezza che l'utensile non può tagliare, o una fresa cilindrica, viene rifiutata.
* **Un percorso breve per la punta** (`src/drill.rs`): `drill_order = nearest|optimized` (`--drill-order`) mette i fori di ciascun utensile su un percorso breve dal punto di partenza dell'utensile, mantenendo l'ordine degli utensili, e `drills` dice di quanto il percorso è più breve rispetto all'ordine del file; `file` (predefinito) conserva l'ordine del file.
* **Il tempo del lavoro** (`src/simulate.rs`): con `rapid_mm_min` impostato, `isolate` stampa anche il tempo stimato del G-code scritto (lo stesso percorso del programma che fa `simulate`, senza le attese del mandrino); senza velocità dei movimenti rapidi non stampa altro, e un tracciato o un disegno DXF non ha tempo.
* **Il formato di foratura nella finestra** (`src/window.rs`): Anche la finestra lo chiede: un file di foratura rifiutato apre una domanda con i formati (nessuno è segnato, sceglie solo un clic) e l'elenco della sezione foratura lo cambia; la finestra conserva la scelta solo finché è aperta.
* **La prova a vuoto nella finestra** (`src/window.rs`): il pulsante «Prova a vuoto» percorre il G-code con cui sarebbero scritti i percorsi (non si scrive nulla) e mostra il tempo, la scatola in cui si muove, il taglio più profondo e i suoi rilievi nella lingua della finestra; il gruppo «Macchina» raccoglie la velocità rapida e i limiti della macchina (`machine_profile`, il piano, il margine, il taglio più profondo e il mandrino più veloce), e un limite superato è un rilievo.
* **Il percorso dell'utensile nell'immagine** (`src/toolpath.rs`): la casella «Mostra il percorso dell'utensile» percorre il G-code con cui sarebbero scritti i percorsi e disegna ciò che farebbe la macchina al posto delle bande delle passate: i movimenti rapidi in grigio, le discese in rosso e ogni tratto di taglio in un colore dal blu (appena sotto la superficie) all'ambra (il taglio più profondo), con gli archi disegnati come archi; lo zoom, lo spostamento e «Adatta» dell'immagine agiscono su di esso, e l'impostazione `depth_step_mm` è ora un parametro della finestra.
* **Ponti lontani dagli angoli** (`src/drill.rs`): `tab_corner_clearance_mm` (0 per impostazione predefinita, che distribuisce i ponti in modo uniforme lungo ogni percorso come prima) sposta un ponte che cadrebbe su un angolo del taglio lungo il percorso, a passi di un quarto della distanza, fino al punto più vicino in cui il percorso gira al massimo di 20 gradi entro il varco e la distanza da ogni lato; un ponte che non trova un tale punto resta dov'era ed è contato e segnalato (`route` avvisa, la finestra aggiunge una nota). Il numero dei ponti (`tab_count`), la loro larghezza (`tab_width_mm`) e il tratto più corto fra due (`tab_min_length_mm`) sono parametri della finestra.
* **Un programma non resta mai scritto a metà:** ogni file che il programma scrive (G-code, HP-GL, file di foratura, disegni, dalla riga di comando e dalla finestra) va in un nuovo file accanto a quello vero e viene rinominato sopra di esso, così un'interruzione o un disco pieno lasciano intero il file vecchio; un file di sola lettura non viene sostituito.
* **La forma del taglio attorno alla scheda** (`src/corners.rs`): `outline_corner_radius_mm` (0 per impostazione predefinita, che lascia gli angoli vivi come disegnati) arrotonda ogni angolo dei percorsi chiusi del contorno con un arco di quel raggio prima che l'utensile lo percorra; un angolo i cui lati sono troppo corti per il raggio (un arco occupa al massimo metà di ogni lato) riceve il raggio più grande che entra e viene contato e segnalato. `outline_min_cutout_mm` (0 per impostazione predefinita) omette i ritagli del contorno (percorsi chiusi dentro la scheda) il cui riquadro non ha alcun lato più lungo di quel valore. Entrambi valgono per `route` e per il taglio di `plot_outline` e sono parametri della finestra, che nelle sue note dice quanti angoli hanno ricevuto un raggio minore e quanti ritagli sono stati omessi.
* **Il taglio verificato rispetto al piano della macchina:** quando le impostazioni descrivono un piano (`machine_profile`, oppure `machine_x_mm` e `machine_y_mm`, con `machine_margin_mm`), `route` e la finestra rifiutano un taglio che ne esce, con il percorso e il punto in cui va; `--force` lo scrive con un avviso sulla riga di comando. Senza un piano descritto non si controlla nulla, come prima. I fori di un file di foratura o di un plot di fori e un plot dell'isolamento sono verificati rispetto allo stesso piano e rifiutati allo stesso modo.
* **Svuotamento di un'area con anelli** (`src/clearing.rs`): con `rubout_style = rings`, `rubout-area` riempie un rettangolo (`--area`) o i percorsi chiusi di un file (`--contour`, riempimento pari-dispari: un percorso dentro un altro è un foro) con anelli chiusi che seguono il bordo verso l'interno invece di linee avanti e indietro; il primo anello è a mezzo utensile dal bordo, i successivi a un passo di `tool * (1 - rubout_overlap)` più dentro, e si aggiunge un anello lungo il centro quando resterebbe una striscia. `rubout_ring_order` (`outside-in`, l'uso normale, o `inside-out`) resta nel G-code qualunque cosa dica `ordering`. Prima di scrivere qualcosa, i percorsi sono controllati contro il piano della macchina e un percorso che ne esce è rifiutato con il suo numero e la sua passata (`--force` lo scrive comunque); il controllo vale anche per le linee.
* **Archi adattati ai percorsi** (`src/arcs.rs`): `arc_fit_tolerance_mm` (0 per impostazione predefinita, che mantiene tutti i tratti rettilinei come prima; da 0.001 a 0.5 mm) sostituisce ogni serie di movimenti brevi che giace su una circonferenza con un solo `G2` o `G3`, al massimo a quella distanza dal poligono di partenza (il punto più lontano dalla circonferenza e la freccia del tratto più lungo ci stanno insieme). `isolate` dice quanti movimenti ha risparmiato e quanto è lungo il taglio con gli archi e a tratti rettilinei; l'interprete della suite percorre il programma, così i limiti della macchina vedono dove un arco si gonfia. Solo G-code, non insieme a una mappa delle altezze, e un parametro della finestra.
* **Archi nel disegno DXF** (`src/dxf.rs`): con `arc_fit_tolerance_mm` sopra 0 i tratti di un percorso che stanno su un cerchio sono scritti come entità `ARC` e il resto come `LINE` (un arco orario è scritto dalla fine all'inizio, perché un arco DXF è antiorario); un percorso senza archi resta una polilinea, e con 0 (il valore predefinito) il disegno è esattamente quello di prima.
* **Archi nel tracciato** (`src/hpgl.rs`): con `hpgl_arc_fit_tolerance_mm` sopra 0 (0 per impostazione predefinita, che scrive il tracciato esattamente come prima; da 0.001 a 0.5 mm) i tratti di un percorso che stanno su un cerchio sono scritti come `AA` (centro e angolo, positivo in senso antiorario) tra i tratti `PD`, e il centro è controllato contro l'intervallo del tracciato come ogni altra coordinata. Nessun programma che legge i tracciati di una macchina Bungard è stato provato con `AA`, per questo è spento, ed è un parametro della finestra.
* **Una strategia Voronoi** (`src/voronoi.rs`): `voronoi = yes` (no per impostazione predefinita) traccia un solo percorso al centro dello spazio tra due pezzi di rame, ogni punto tanto lontano dall'uno quanto dall'altro, invece di un percorso attorno a ogni pezzo. Il percorso è tracciato solo dove lo spazio non è più largo di `voronoi_max_gap_mm` (1 per impostazione predefinita; da 0.05 a 20) e dove lo strumento ci sta; i punti in cui non ci sta sono elencati con le loro coordinate e lì non si traccia nulla. È una passata di tratti aperti fatta con lo strumento più fine, non può essere attiva insieme a `forced_isolation`, ed entrambe le impostazioni sono parametri della finestra.
* **La serigrafia incisa** (`src/silk.rs`): `eh3d-isocam silk LIVELLO.gto USCITA.nc` unisce i tratti che si toccano alle estremità, taglia una regione lungo il suo bordo e li incide a `silk_depth_mm` con un utensile di `silk_tool_mm`; avvisa che la linea è larga quanto l'utensile ed è tagliata nella scheda, segnala i tratti di altra larghezza (`silk_width_tolerance_mm`) e conta i pad stampati che lascia fuori. Scrive G-code o un disegno DXF, mai un plot.
* **Il rapporto prima del lavoro** (`src/report.rs`): `eh3d-isocam report LIVELLO.gtl` dice le passate, i percorsi, la lunghezza del taglio, gli utensili nell'ordine in cui servono, gli archi, il tempo e le segnalazioni della prova a secco, confronta ogni utensile con la tabella CSV del magazzino utensili (`crib_file`: una fresa dal suo diametro, una punta a V o un incisore dalla larghezza che taglia alla profondità del lavoro) e aggiunge i controlli del livello (punti in cui l'utensile non passa, zone problematiche, regole di progetto). Termina con 2, il codice di uscita di una verifica non superata, quando c'è qualcosa da guardare. La finestra fa lo stesso rapporto e gli stessi controlli senza schermo (`Window::report_text`, `Window::checks_text`); i pulsanti che li richiamano non sono ancora scritti.
* **Dove va il lavoro sul piano** (`src/config.rs`): `offset_x_mm` e `offset_y_mm` (0 per impostazione predefinita, da -10000 a 10000) spostano ogni uscita della stessa quantità, dopo la scala e i punti di riferimento: i percorsi del rame, i fori di un file di foratura e il taglio attorno alla scheda, così un lavoro può essere collocato ovunque sul piano della macchina; i limiti della macchina (`machine_profile`) rifiutano ancora un programma che lo spostamento porta fuori dal piano.

## 🧩 Ruolo in EH3D

EH3D-ISOCAM è un programma della EH3D Fabrication Suite. Funziona come libreria e riga di comando e, compilato con `--features gui`, come finestra con l'aspetto comune agli altri programmi della suite. Legge e scrive file semplici, quindi può essere usato da solo o tra gli altri programmi.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-ISOCAM: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>


Come si incastrano le parti di questo repository: chi lo usa, cosa contiene e da cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata con il codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/isocam-window.png" alt="la finestra con il livello di esempio dopo il calcolo dei percorsi" width="100%">
</p>

<p align="center"><em>La finestra con il livello di esempio di `examples/`, dopo il calcolo dei percorsi: il rame in oro, i percorsi dell'utensile intorno in arancione, i parametri e i fori a sinistra. L'immagine è stata scritta dalla modalità immagine (`--shot`) del programma pubblicato, con i parametri predefiniti; nessuno ha ancora usato la finestra su uno schermo.</em></p>

## ✨ Funzionalità

* **Libreria e riga di comando:** ogni comando di `eh3d-isocam` è una funzione della libreria, così un altro programma della suite può chiamarla senza avviare un processo.
* **Test con input danneggiati:** i test forniscono anche file vuoti, spazzatura, numeri enormi e file tagliati, e nessuno può andare in panico.
* **Nessuna ipotesi:** un valore privo di senso è un errore che dice quale e perché, mai un risultato che sembra solo giusto.
* **Nessun codice unsafe:** `#![forbid(unsafe_code)]` nella libreria e nel programma.
* **Ogni valore regolato è un'impostazione:** niente di ciò che una persona può voler cambiare è nascosto nel codice; un valore sbagliato è un errore con la sua riga.
* **Unità a scelta:** le lunghezze in un file di impostazioni o sulla riga di comando possono essere scritte in millimetri, mil o pollici; il G-code può essere scritto in pollici e lo schermo può mostrare mil.
* **File più sicuri:** il G-code inizia con l'intestazione standard (generatore, unità, file di origine con il suo SHA-256), un'uscita che è anche un ingresso dell'esecuzione viene rifiutata, un tracciato con una coordinata oltre 32767 unità viene rifiutato, `--units mm|inch` dà le unità di un file di foratura che non le dice (un file con fori minuscoli e senza unità viene rifiutato senza di esso) e il contorno di tratti separati si unisce con un indice, così cinquantamila segmenti richiedono un attimo.
* **Uscita controllata e documentata:** il file dei fori dice in un commento che le sue coordinate sono millesimi di pollice interi senza punto decimale e di quanto può sbagliare l'arrotondamento; i test rileggono il G-code delle passate e quello della riga di comando con il lettore della suite, che non trova alcun avviso, alcun movimento rapido nel materiale e alcun taglio con il mandrino fermo.
* **Segni da una tabella:** `--fiducials-csv FILE` legge le coppie di segni (x di progetto, y di progetto, x misurata, y misurata; una riga di intestazione e le righe che iniziano con `#` vengono omesse), così l'uscita di `eh3d-vision align --isocam-args` si usa così com'è.

## 🔒 Sicurezza e protezione

| Minaccia | Difesa |
|---|---|
| Un file danneggiato, tagliato o vuoto | nessun panico: i test tagliano un input valido in ogni posizione e forniscono spazzatura |
| Un numero privo di senso (negativo, non finito, assurdamente grande) | rifiutato con un errore che nomina il valore; nulla viene arrotondato in qualcosa di plausibile |
| Uso non sicuro della memoria | Rust sicuro e semplice con `forbid(unsafe_code)` |

**Cosa non è difeso:** un risultato prodotto senza errori non è un risultato verificato. Finché non sono impostati un profilo di macchina o dei limiti, nulla qui conosce i limiti di una macchina e il programma non ha avuto revisione indipendente. Segnalate una vulnerabilità in privato (vedi [SECURITY.md](SECURITY.md)).

## 🔌 Interfacce

La libreria è `eh3d_isocam` (`use eh3d_isocam::...`); la riga di comando è `eh3d-isocam`. Ogni comando stampa il risultato sullo standard output e segnala un errore sullo standard error con un codice di uscita diverso da zero. Non c'è accesso alla rete. Il testo della guida (`eh3d-isocam help`) è in inglese:

Il codice di uscita segue la convenzione della suite: 0 se l'esecuzione è andata bene, 1 se il lavoro è fallito (per esempio un file che non si può leggere), 2 se una verifica non è superata e 64 se la riga di comando è stata usata male (un comando o un'opzione sconosciuti, o qualcosa che un comando richiede e manca). `check`, `drc`, `report` e `simulate` terminano con 2 per un rilievo e anche quando non trovano nulla ma non hanno potuto controllare una parte dei file (rame non disegnato, file forse troncato, asole escluse dai fori, programma senza movimenti): il risultato è non conclusivo, non superato. `inconclusive_exit_zero = yes` nel file delle impostazioni (`--inconclusive-exit-zero yes`) chiude con 0 un'esecuzione non conclusiva, e l'output lo dice ancora.

```text
eh3d-isocam isolate LAYER.gtl OUT.nc|OUT.plt|OUT.dxf  paths round the copper (G-code, HP-GL for a .plt, DXF for a .dxf)
eh3d-isocam check LAYER.gtl                      places where the tool does not fit between pieces of copper
eh3d-isocam info LAYER.gtl                       passes, paths each way round, travel through the air
eh3d-isocam preview LAYER.gtl [OUT.svg|OUT.txt]    the passes drawn over the copper, as SVG or text
eh3d-isocam drc LAYER.gtl [--drills F.ncd]       design rules, with the place of every finding
eh3d-isocam drills IN.ncd OUT.ncd|OUT.plt [--align]  read, turn over, panel and add alignment holes; .plt = a pen per drill
eh3d-isocam route OUTLINE OUT.plt|OUT.ncd        path of the tool round the board
eh3d-isocam rubout-area OUT.nc|OUT.plt|OUT.dxf [LAYER.gtl] --area X0,Y0,X1,Y1|--contour FILE  parallel lines of a tool that clear an area or fill closed paths, cut to the copper of LAYER
eh3d-isocam kind FILE...                        say what kind of file each one is (Gerber, old-style Gerber, Excellon, HP-GL, DXF)
eh3d-isocam mask COPPER.gtl OUT.gts [--mask-layer F] openings of the solder mask, from the mask layer or the pads
eh3d-isocam config                               every setting with its default, as a file
eh3d-isocam [gui] [LAYER.gtl]                    the window (a build with --features gui); with no arguments it opens
eh3d-isocam gui [LAYER.gtl] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
options: --config FILE  --outline FILE  --drills FILE  --force  and every setting by its name (--fine-tool-mm 0.15, --fine-tool-mm 8mil, --forced-isolation yes, --fiducial "0,0,0.1,0.05")
old-style Gerber (no format statement): --apertures FILE  --gerber-format 2.3  --gerber-zeros leading|trailing  --gerber-units inch|mm  --aperture-units mil|mm|inch
drill and routing files: --excellon-format auto|2.4   (2.4 = two digits before the point, four after)
drill files: --drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz   (i file di foratura senza formato dei numeri dichiarato sono rifiutati senza una scelta)
tools from the crib: --crib FILE  --crib-fine N  --crib-coarse N  --crib-route N  --crib-fine-width-mm W   (N = the number of the tool in the table of eh3d-tools; 0 = keep the setting; W = the width the V-bit is to cut, the depth follows)
machine limits: --machine-profile none|ccd-mtc|ccd2-mtc  --machine-x-mm N  --machine-y-mm N  --machine-margin-mm N  --machine-max-depth-mm N  --machine-max-rpm N   (0 = not checked)
dry run of a program: eh3d-isocam simulate PROGRAM.nc [--rapid-mm-min N]   (time, box, deepest cut, findings with their lines; exit code 2 on any finding)
depth and surface: --depth-step-mm N  --height-map FILE  --heightmap-ref-x-mm N  --heightmap-ref-y-mm N  --heightmap-max-segment-mm N  --heightmap-max-range-mm N  --heightmap-extrapolate-edge yes|no   (the map is the text file of EH3D-AUTOLEVEL)
drill order: --drill-order file|nearest|optimized   (the holes of each tool in a short path from --start-x-mm and --start-y-mm; file keeps the order of the file)
clearing an area: --rubout-style lines|rings  --rubout-ring-order outside-in|inside-out  --rubout-overlap N  --rubout-lines-tool-mm N   (rings follow the edge inwards, never cut to a layer; the paths are checked against the machine table first)
work on the table: --offset-x-mm N  --offset-y-mm N   (every output is moved by this much, after the scale and the reference points; the machine limits still apply)
```

```text
EH3D-ISOCAM/
├── src/
│   ├── arcs.rs                                  archi adattati a serie di movimenti brevi, con tolleranza
│   ├── board.rs                                 i passi condivisi da riga di comando e finestra
│   ├── browse.rs                                l'elenco dei file della finestra che apre un file
│   ├── clearing.rs                              lo svuotamento di un'area con anelli, nell'ordine richiesto e dentro l'area
│   ├── config.rs                                tutti i valori regolabili, da un file di impostazioni
│   ├── corners.rs                               gli angoli del contorno arrotondati e i suoi piccoli ritagli omessi
│   ├── crib.rs                                  gli utensili del magazzino e la larghezza di taglio di ciascuno
│   ├── draw.rs                                  ciò che disegna la finestra: le forme e i triangoli delle regioni
│   ├── drill.rs                                 fori e contorno della scheda, letti e scritti
│   ├── dxf.rs                                   le passate come disegno DXF
│   ├── eh3dfile.rs                              il progetto .eh3d: entra il rame del lavoro, i programmi nel loro ramo
│   ├── filetype.rs                              di che tipo è un file di ingresso
│   ├── gcode.rs                                 i percorsi come G-code
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── heightmap.rs                             la mappa delle altezze del piano, letta dal file di EH3D-AUTOLEVEL
│   ├── hpgl.rs                                  i percorsi come file di tracciamento HP-GL
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── layers.rs                                i pad della maschera e il contorno della scheda, con ogni copia e blocco al suo posto
│   ├── machine.rs                               il piano, il margine e i limiti di profondità e mandrino della macchina, e il controllo di un programma rispetto a essi
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── preview.rs                               le passate disegnate in SVG o testo
│   ├── report.rs                                il rapporto prima del lavoro, gli utensili contro il magazzino e i controlli
│   ├── shot.rs                                  la modalità immagine della finestra (--shot): i suoi argomenti, letti e verificati senza schermo
│   ├── silk.rs                                  la serigrafia incisa: tratti uniti, regioni tagliate lungo il bordo
│   ├── simulate.rs                              la prova a vuoto di un programma G-code: tempo, percorso, taglio più profondo e rilievi in otto lingue
│   ├── toolpath.rs                              il percorso dell'utensile di un programma per l'immagine: rapido, discesa e taglio per profondità
│   ├── viewport.rs                              zoom e spostamento dell'immagine, in semplici numeri
│   ├── voronoi.rs                               la strategia Voronoi: un percorso al centro di uno spazio
│   └── window.rs                                lo stato della finestra senza schermo: livello, parametri, percorsi, esportazione e stato
├── tests/
│   ├── fuzz.rs                                  test con seme fisso: file danneggiati, tagli e numeri strani
│   ├── gerber_paths.rs                          test di contorno, maschera e serigrafia con ripetizioni, blocchi e macro
│   ├── advanced.rs                              isolamento forzato, correzione, maschera, unità, anteprima
│   ├── cli_reading.rs                           test di lettura dei file: il limite di dimensione, testo non UTF-8, avvisi per codice
│   ├── crib.rs                                  test degli utensili presi dal magazzino
│   ├── dxf_arcs.rs                              test del disegno DXF con archi
│   ├── hpgl_arcs.rs                             test degli archi nel tracciato
│   ├── voronoi.rs                               test della strategia Voronoi
│   ├── curve_paths.rs                           test degli archi adattati ai percorsi
│   ├── depth_and_levelling.rs                   test delle passate di profondità e del taglio secondo una mappa delle altezze
│   ├── excellon_format.rs                       test del formato 2.4 delle coordinate di un file di foratura
│   ├── files.rs                                 test dei file di foratura e contorno
│   ├── isocam.rs                                test della libreria e della riga di comando
│   ├── job_report.rs                            test del rapporto prima del lavoro e del controllo del magazzino
│   ├── job_safety.rs                            test dei limiti della macchina e della prova a vuoto
│   ├── kinds.rs                                 tolleranza per pad, riempimenti, tipi di file, penne, DXF
│   ├── layout.rs                                test di doppia faccia, pannelli, regole e riga di comando
│   ├── multi.rs                                 test di utensili, rame residuo, verso, ordine e impostazioni
│   ├── problems.rs                              test delle zone problematiche, della tolleranza e dei fori di allineamento
│   ├── silkscreen.rs                            test della serigrafia incisa
│   ├── readme.rs                                test che eseguono ciò che promettono il README e gli script run
│   ├── window_checks.rs                         test dei controlli e del rapporto nella finestra
│   ├── window_cli.rs                            test che una compilazione senza la funzione gui resti una riga di comando
│   ├── reqs.rs                                  test del registro dei requisiti
│   └── project.rs                               test del progetto: rami, superato, riga di comando e finestra
├── examples/
│   ├── crib.csv                                 un magazzino di esempio (CSV) per provare --crib
│   ├── isocam.cfg                               tutte le impostazioni con il valore predefinito, da copiare e modificare
│   └── sample.gtl                               un esempio per provare il programma
├── docs/
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   └── structure.json                           dati dell'immagine di Struttura
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner, schermate della finestra e le immagini di Architettura e Struttura
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

**Il progetto della suite.** Un file `.eh3d` ha un ramo per ogni programma. `project info FILE.eh3d` mostra i livelli del lavoro (il ramo `manufacturing/`, un pacchetto `.eh3dproj`) e i programmi tenuti nel progetto; `project isolate FILE.eh3d [--layer NOME] [--plt]` isola ogni livello rame del lavoro (o quello nominato), con le stesse opzioni e gli stessi rifiuti di `isolate`, e tiene il programma solo nel ramo `isocam/`, con una copia del livello e il contenuto del ramo da cui viene. Se poi il lavoro cambia, `project info` avvisa che i programmi sono superati e termina con 2. Nella finestra, un `.eh3d` trascinato apre i livelli rame del suo lavoro (scelti da un elenco) e il programma si salva nel progetto. Quando il salvataggio toglierebbe una firma del progetto o del suo ramo, la finestra chiede prima e senza consenso non scrive nulla. La finestra non scrive sopra un progetto che un altro programma ha salvato da quando è stato aperto o salvato in essa, neanche se è stato salvato mentre una domanda attendeva: lo dice e offre di rileggere il progetto (con lo stesso livello se il lavoro lo ha ancora), di salvarne una copia con un altro nome con il programma dentro, o di chiudere. Anche il comando `project isolate` lo controlla: se un altro programma salva il progetto mentre si preparano i programmi, non si scrive nulla sopra.

## ⚙️ Configurazione

Ogni valore regolabile è un'impostazione con un valore predefinito: diametri, passate e passo laterale dell'utensile fine e di quello grosso, la rimozione del rame residuo, la profondità, l'avanzamento e la velocità, il verso, il punto di partenza, l'inizio di ogni percorso e l'ordine, l'utensile che taglia la scheda, i fori di allineamento, lo specchio, la rotazione e il pannello, e le regole di progetto. `eh3d-isocam config` le stampa tutte come file (`examples/isocam.cfg` è quel file); `--config FILE` ne legge uno, e ogni impostazione può essere data sulla riga di comando come opzione con lo stesso nome (`--fine-tool-mm 0.15`), che prevale sul file. Un valore privo di senso è un errore che indica la riga. I limiti fissi vivono nel codice come costanti con nome e sono coperti da test. Anche l'isolamento forzato, i percorsi più leggeri, la scala e i punti di riferimento, il margine della maschera di saldatura, le unità e la larghezza dell'anteprima in testo sono impostazioni. Anche il formato delle coordinate di un file di foratura (`excellon_format`: `auto` o `2.4`) è un'impostazione.

**Modalità server.** `--to-server` conserva sul server EH3D, come artefatto, il file che scrivono `isolate`, `drills`, `route`, `mask` o `rubout-area` (G-code, HP-GL, DXF o un file di foratura) e il rapporto di `simulate`, con il comando e i valori principali con cui è stato fatto, così gli altri programmi della suite lo trovano lì. Il collegamento è l'unico client della suite (`eh3d-serverclient` di EH3D-COMMON) e le sue chiavi stanno nel file delle impostazioni: `server_address` (`host:port`; vuoto significa spento), `server_token` (solo scrittura, mai mostrato), `server_machine`, `server_timeout_s` (da 1 a 120, 15 predefinito), `server_retries` (da 0 a 5, 2 predefinito), `server_mdns` (`off` predefinito) e `server_max_answer_mib` (da 1 a 256, 8 predefinito). I rifiuti del server vengono spiegati dal loro codice nella lingua del sistema. `eh3d-isocam server status --config FILE` mostra le impostazioni (il token come `***`) e la risposta del server. Senza indirizzo non viene inviato nulla e il lavoro locale non dipende mai dal server.

## 🚀 Avvio rapido

Serve una toolchain Rust stabile (1.89 o più recente).

```bash
cargo build --release
cargo test
cargo run --release -- isolate examples/sample.gtl examples/sample.nc --passes 2
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

Per fare un'immagine della finestra senza aprirla a mano, eseguila con `--shot FILE.png` (anche `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): si apre con quella dimensione, salva il PNG, non conserva impostazioni e si chiude da sola (codice di uscita 0 se il file è stato scritto, 1 se no, 2 per argomenti errati).

## 🧪 Test

La suite ha 672 test (`cargo test`, eseguiti su Windows e Linux nella CI). Verificano i casi normali, i casi limite e gli input danneggiati: file vuoti, spazzatura e file tagliati non causano mai un panico. La CI esegue anche `cargo fmt --check`, `cargo clippy` con gli avvisi come errori e `python -I tools/ci_validate.py`.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`; ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano il programma, `test.bat` / `test.sh` eseguono i test e `run.bat` / `run.sh` lo eseguono con un esempio. Le versioni sono pubblicate su GitHub.

### Download

Ogni versione contiene il programma con la sua finestra per Windows (64 e 32 bit), Linux (64 bit) e macOS (Apple silicon e Intel), come `<nome>-<versione>-<sistema>.zip` (Windows) o `.tar.gz` con il programma, la licenza, il leggimi, l'icona e gli esempi. I file sono costruiti da GitHub Actions, elencati in `SHA256SUMS` e firmati con la chiave di EH3D. Per controllare un download, confronta il suo hash con il file `.sha256` accanto ad esso (`sha256sum -c`) e verifica la firma con il file `.sig` accanto ad esso (`ssh-keygen -Y verify`).

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-ISOCAM" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-ISOCAM/
├── src/
│   ├── arcs.rs                                  archi adattati a serie di movimenti brevi, con tolleranza
│   ├── board.rs                                 i passi condivisi da riga di comando e finestra
│   ├── browse.rs                                l'elenco dei file della finestra che apre un file
│   ├── clearing.rs                              lo svuotamento di un'area con anelli, nell'ordine richiesto e dentro l'area
│   ├── config.rs                                tutti i valori regolabili, da un file di impostazioni
│   ├── corners.rs                               gli angoli del contorno arrotondati e i suoi piccoli ritagli omessi
│   ├── crib.rs                                  gli utensili del magazzino e la larghezza di taglio di ciascuno
│   ├── draw.rs                                  ciò che disegna la finestra: le forme e i triangoli delle regioni
│   ├── drill.rs                                 fori e contorno della scheda, letti e scritti
│   ├── dxf.rs                                   le passate come disegno DXF
│   ├── eh3dfile.rs                              il progetto .eh3d: entra il rame del lavoro, i programmi nel loro ramo
│   ├── filetype.rs                              di che tipo è un file di ingresso
│   ├── gcode.rs                                 i percorsi come G-code
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── heightmap.rs                             la mappa delle altezze del piano, letta dal file di EH3D-AUTOLEVEL
│   ├── hpgl.rs                                  i percorsi come file di tracciamento HP-GL
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── layers.rs                                i pad della maschera e il contorno della scheda, con ogni copia e blocco al suo posto
│   ├── machine.rs                               il piano, il margine e i limiti di profondità e mandrino della macchina, e il controllo di un programma rispetto a essi
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── preview.rs                               le passate disegnate in SVG o testo
│   ├── report.rs                                il rapporto prima del lavoro, gli utensili contro il magazzino e i controlli
│   ├── shot.rs                                  la modalità immagine della finestra (--shot): i suoi argomenti, letti e verificati senza schermo
│   ├── silk.rs                                  la serigrafia incisa: tratti uniti, regioni tagliate lungo il bordo
│   ├── simulate.rs                              la prova a vuoto di un programma G-code: tempo, percorso, taglio più profondo e rilievi in otto lingue
│   ├── toolpath.rs                              il percorso dell'utensile di un programma per l'immagine: rapido, discesa e taglio per profondità
│   ├── viewport.rs                              zoom e spostamento dell'immagine, in semplici numeri
│   ├── voronoi.rs                               la strategia Voronoi: un percorso al centro di uno spazio
│   └── window.rs                                lo stato della finestra senza schermo: livello, parametri, percorsi, esportazione e stato
├── tests/
│   ├── fuzz.rs                                  test con seme fisso: file danneggiati, tagli e numeri strani
│   ├── gerber_paths.rs                          test di contorno, maschera e serigrafia con ripetizioni, blocchi e macro
│   ├── advanced.rs                              isolamento forzato, correzione, maschera, unità, anteprima
│   ├── cli_reading.rs                           test di lettura dei file: il limite di dimensione, testo non UTF-8, avvisi per codice
│   ├── crib.rs                                  test degli utensili presi dal magazzino
│   ├── dxf_arcs.rs                              test del disegno DXF con archi
│   ├── hpgl_arcs.rs                             test degli archi nel tracciato
│   ├── voronoi.rs                               test della strategia Voronoi
│   ├── curve_paths.rs                           test degli archi adattati ai percorsi
│   ├── depth_and_levelling.rs                   test delle passate di profondità e del taglio secondo una mappa delle altezze
│   ├── excellon_format.rs                       test del formato 2.4 delle coordinate di un file di foratura
│   ├── files.rs                                 test dei file di foratura e contorno
│   ├── isocam.rs                                test della libreria e della riga di comando
│   ├── job_report.rs                            test del rapporto prima del lavoro e del controllo del magazzino
│   ├── job_safety.rs                            test dei limiti della macchina e della prova a vuoto
│   ├── kinds.rs                                 tolleranza per pad, riempimenti, tipi di file, penne, DXF
│   ├── layout.rs                                test di doppia faccia, pannelli, regole e riga di comando
│   ├── multi.rs                                 test di utensili, rame residuo, verso, ordine e impostazioni
│   ├── problems.rs                              test delle zone problematiche, della tolleranza e dei fori di allineamento
│   ├── silkscreen.rs                            test della serigrafia incisa
│   ├── readme.rs                                test che eseguono ciò che promettono il README e gli script run
│   ├── window_checks.rs                         test dei controlli e del rapporto nella finestra
│   ├── window_cli.rs                            test che una compilazione senza la funzione gui resti una riga di comando
│   ├── reqs.rs                                  test del registro dei requisiti
│   └── project.rs                               test del progetto: rami, superato, riga di comando e finestra
├── examples/
│   ├── crib.csv                                 un magazzino di esempio (CSV) per provare --crib
│   ├── isocam.cfg                               tutte le impostazioni con il valore predefinito, da copiare e modificare
│   └── sample.gtl                               un esempio per provare il programma
├── docs/
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   └── structure.json                           dati dell'immagine di Struttura
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner, schermate della finestra e le immagini di Architettura e Struttura
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* La finestra non è stata vista su uno schermo; usa le impostazioni predefinite oltre ai parametri che mostra e non copre i comandi `check`, `drc`, `info`, `preview` e `rubout-area`: restano nella riga di comando.
* Non è stato provato né su una macchina né con una raccolta di file reali, e non ha avuto alcuna revisione indipendente.
* I percorsi sono esatti a mezza cella, non alla curva stessa; la strategia Voronoi è stata provata solo su piste sintetiche, un percorso forzato lascia che un utensile più largo dello spazio tocchi il rame da entrambi i lati, la correzione con punti di riferimento sposta i percorsi ma mantiene la dimensione dello scostamento dell'utensile, la scala è rispetto al centro della scheda, non c'è un livello di serigrafia e nessuna scheda è stata fresata con questi percorsi.
* La maschera di saldatura segue i pad come disegnati (ogni flash, comprese le forme di una macro o di un'apertura a blocco); le piste restano coperte e un margine negativo non rimpicciolisce una regione.
* La rimozione del rame residuo avviene con anelli di un utensile più largo a distanza dal rame: i punti più stretti di quell'utensile conservano il loro rame, e non segue il bordo della scheda.
* I tratti omessi per un utensile più fine sono decisi su una griglia con due celle di margine; si preferisce tagliare un tratto due volte che lasciarlo non tagliato.
* I file di foratura sono scritti in millesimi di pollice interi (convenzione dei programmi Bungard): un diametro `T1C0.8` senza unità è letto come millimetri da 0,2 in su e come pollici al di sotto; i file con asole o percorsi di fresatura li lasciano fuori con una nota. I file scritti sono stati riletti solo dai lettori di questa suite, non da altri programmi o macchine.
* Le regole di progetto non arrotondano gli angoli di un pad quadrato e non controllano il rame rispetto al bordo della scheda né alla solder mask; il controllo degli anelli prende il pad come disegnato nel livello Gerber.
* Gli utensili del magazzino si leggono dalla sua tabella CSV, non dal file JSON, e la finestra non usa il magazzino; la larghezza di una fresa a V si calcola dall'angolo, dalla profondità e da una punta piana impostata a mano, non si misura.

**Prossimi passi**

* Vedere la finestra su uno schermo e portarvi i controlli della riga di comando (`check`, `drc`, l'anteprima).
* Confrontare la strategia Voronoi e la correzione con punti di riferimento con schede fresate e con misure di una telecamera.
* Livelli di serigrafia.
* Confrontare i percorsi con schede realmente fresate e provarlo con file reali e con gli altri programmi della suite.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): i lettori di Gerber, Excellon e G-code
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): i formati di file delle macchine Bungard: foratura, tracciamento e contorni
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): il visualizzatore dei livelli Gerber
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): il magazzino utensili condiviso dai programmi CAM
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): il controllo del G-code prima che arrivi a una macchina
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): la mappa delle altezze e la correzione del G-code
* [EH3D-VISION-STUDIO](https://github.com/JuanenRac/EH3D-VISION-STUDIO): le telecamere, i fiduciali e l'ispezione

## 📚 Documentazione

* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.
* [Dati di architettura e struttura](docs/architecture.json): i dati da cui si disegnano le due immagini.

## 🤝 Contribuire e comunità

* Prima di una pull request eseguite `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnalate una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
