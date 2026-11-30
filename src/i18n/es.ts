import type { Strings } from './en';

/** Spanish (Spain) strings, with the same keys as `en`. */
export const es: Strings = {
	app: {
		name: 'KawaGIIF',
	},

	nav: {
		home: 'Inicio',
		storage: 'Biblioteca',
		editor: 'Editor',
		memeboard: 'Memeboard',
		party: 'Party',
		settings: 'Ajustes',
		backHome: 'Volver al inicio',
		title: 'Navegación principal',
	},

	common: {
		loading: 'Cargando…',
		cancel: 'Cancelar',
		save: 'Guardar',
		discard: 'Descartar',
		apply: 'Aplicar',
		delete: 'Eliminar',
		dismiss: 'Descartar',
	},

	errors: {
		generic: (detail: string) => `Algo salió mal: ${detail}`,
		overlaysSkipped: (missing: number, notPlaced: number, poolSize: number) => {
			const parts: string[] = [];
			if (missing > 0)
				parts.push(
					`${missing} animación${missing === 1 ? '' : 'es'} guardada${missing === 1 ? '' : 's'} omitida${missing === 1 ? '' : 's'}: archivo${missing === 1 ? '' : 's'} no encontrado${missing === 1 ? '' : 's'}.`,
				);
			if (notPlaced > 0)
				parts.push(
					`${notPlaced} animación${notPlaced === 1 ? '' : 'es'} no ${notPlaced === 1 ? 'cupo' : 'cupieron'}. Sube “Animaciones simultáneas” en Ajustes (ahora ${poolSize}).`,
				);
			return parts.join(' ');
		},
	},

	home: {
		minimizeToTray: 'Minimizar a la bandeja',
		panic: {
			button: 'Quitar ventanas',
		},
	},

	update: {
		title: (version: string) => `Nueva versión (●´ω｀●) v${version}`,
		install: 'Actualizar',
		installing: 'Actualizando…',
		dismiss: 'Cerrar',
	},

	storage: {
		play: 'Reproducir',
		pause: 'Pausa',
		title: 'Biblioteca',
		import: 'Importar archivos',
		empty: "Ningún archivo coincide con los filtros ┐('~`;)┌",
		emptyLibrary: 'Aún no hay nada aquí o(╥﹏╥)o',
		emptyHint:
			'Importa archivos multimedia para empezar a llenar tu escritorio.',
		emptyFilteredHint: 'Prueba con otra búsqueda o limpia los filtros.',
		rejected: (names: string[]) =>
			`No se importó (el contenido no coincide con la extensión): ${names.join(', ')}`,
		tooLarge: (names: string[]) =>
			`No se importó (demasiado grande para mostrarse sin riesgo): ${names.join(', ')}`,
		dropSkipped: (names: string[]) =>
			`No se importó (no es un GIF, vídeo ni imagen): ${names.join(', ')}`,
		dropHint: 'Suelta para importar',
		search: 'Buscar por nombre…',
		types: {
			all: 'Todos',
			gif: 'GIF',
			mp4: 'MP4',
			webm: 'WEBM',
			jpeg: 'JPEG',
			png: 'PNG',
			webp: 'WEBP',
			svg: 'SVG',
			mp3: 'MP3',
			wav: 'WAV',
			ogg: 'OGG',
		},
		tabs: {
			visual: 'Imágenes y vídeos',
			audio: 'Audios',
		},
		sort: {
			label: 'Ordenar',
			nameAsc: 'Nombre A-Z',
			nameDesc: 'Nombre Z-A',
			dateNew: 'Más recientes primero',
			dateOld: 'Más antiguos primero',
		},
		largeImport: {
			title: 'Archivo grande',
			fileEntry: (name: string, size: string) => `“${name}” (${size})`,
			body: (list: string, total: string) =>
				`Vas a importar ${list}. En conjunto ocupan ${total} en el disco, y KawaGIIF guarda su propia copia de cada archivo. ¿Continuar?`,
			confirm: 'Importar igualmente',
		},
		replaceImport: {
			title: '¿Reemplazar archivos?',
			body: 'Estos archivos ya están en tu biblioteca. ¿Quieres reemplazarlos por la nueva versión? Las etiquetas y las animaciones colocadas se conservan.',
			confirm: 'Reemplazar',
			skip: 'Omitir',
		},
		renameHint: 'Doble clic para renombrar',
		renameLabel: 'Nombre del archivo',
		missingFile: 'Archivo no encontrado',
		missingFileHint:
			'Este archivo se eliminó de la carpeta de medios. Elimina la entrada o importa el archivo de nuevo.',
		select: {
			start: 'Seleccionar',
			all: 'Seleccionar todo',
			done: 'Listo',
			count: (n: number) => `${n} seleccionado${n === 1 ? '' : 's'}`,
			delete: (n: number) => `Eliminar (${n})`,
			tags: (n: number) => `Etiquetas (${n})`,
			toggle: (name: string) => `Seleccionar “${name}”`,
		},
		deleteConfirm: {
			title: (name: string, count: number) =>
				count === 1 ? `¿Eliminar “${name}”?` : `¿Eliminar ${count} archivos?`,
			body: (count: number) =>
				count === 1
					? 'KawaGIIF lo quitará de tu biblioteca y eliminará solo su propia copia.'
					: 'KawaGIIF los quitará de tu biblioteca y eliminará solo sus propias copias.',
			placed: (count: number) =>
				count === 1
					? 'Se está mostrando en tu escritorio ahora mismo y también desaparecerá de allí.'
					: 'Algunas se están mostrando en tu escritorio ahora mismo y también desaparecerán de allí.',
			keep: 'Conservar',
			confirm: (count: number) =>
				count === 1 ? 'Eliminar' : `Eliminar ${count} archivos`,
		},
	},

	tags: {
		label: 'Etiquetas',
		none: 'Sin etiquetas',
		add: 'Añadir una etiqueta',
		edit: 'Editar etiquetas',
		remove: (tag: string) => `Quitar la etiqueta ${tag}`,
		manage: 'Etiquetas',
		manageEmpty: 'Todavía no hay etiquetas en la biblioteca.',
		search: 'Buscar etiquetas…',
		noMatches: "Ninguna etiqueta coincide con tu búsqueda ┐('~`;)┌",
		useAsFilter: 'Usar como filtro',
		filtering: 'Filtrando',
		removeFilter: (tag: string) => `Dejar de filtrar por “${tag}”`,
		clearFilters: 'Limpiar filtros',
		usedBy: (n: number) => (n === 1 ? '1 archivo' : `${n} archivos`),
		rename: 'Renombrar',
		deleteTitle: (tag: string) => `¿Eliminar la etiqueta “${tag}”?`,
		deleteBody: (n: number) =>
			`Se quitará de ${n === 1 ? '1 archivo' : `${n} archivos`}. Los archivos en sí no se eliminan.`,
		bulk: {
			placeholder: 'Filtra o crea una etiqueta',
			hint: 'Haz clic en una etiqueta para añadirla a todos los archivos seleccionados, o para quitarla de todos.',
		},
	},

	editor: {
		undo: 'Deshacer',
		save: 'Guardar',
		panels: {
			storage: 'Almacenamiento',
			control: 'Control',
			edit: 'Edición',
			collapse: (title: string) => `Plegar ${title}`,
			expand: (title: string) => `Desplegar ${title}`,
			resizeStorage: 'Arrastra para cambiar el tamaño de Almacenamiento',
		},
		sidebarEmpty: 'Primero importa archivos en la Biblioteca (≧◡≦).',
		sidebarHint: 'Arrástralo al escritorio para colocarlo',
		sidebarNoMatches: 'Ningún archivo coincide con la búsqueda.',
		canvasHint:
			'Arrastra una animación desde Almacenamiento al escritorio para colocarla.',
		placedTitle: 'Colocadas',
		placedEmpty: 'Todavía no has colocado ninguna animación.',
		removeItem: 'Quitar del escritorio',
		saveConfirm: {
			title: '¿Aplicar los cambios?',
			added: (n: number) => (n === 1 ? '1 añadida' : `${n} añadidas`),
			moved: (n: number) =>
				n === 1
					? '1 movida o redimensionada'
					: `${n} movidas o redimensionadas`,
			removed: (n: number) => (n === 1 ? '1 quitada' : `${n} quitadas`),
			noChanges: 'No hay cambios pendientes.',
		},
		undoConfirm: {
			title: '¿Descartar todos los cambios?',
			body: 'El escritorio volverá a como estaba la última vez que guardaste. Los cambios hechos desde entonces se perderán.',
			confirm: 'Descartar cambios',
		},
		exitGuard: {
			title: 'Tienes cambios sin guardar',
			body: 'Si sales del editor ahora, el escritorio volverá a como estaba la última vez que guardaste.',
		},
	},

	mediaEffects: {
		chroma: 'Quitar fondo verde',
		detected: 'Se ha detectado un fondo verde.',
		notDetected: 'No se ha detectado fondo verde.',
		sticker: 'Contorno de pegatina',
		stickerHint: 'Un borde blanco alrededor de la imagen, como una pegatina.',
	},

	properties: {
		empty:
			'Selecciona una animación del escritorio para editar sus propiedades.',
		opacity: 'Opacidad',
		speed: 'Velocidad',
		rotation: 'Rotación',
		reset: 'Restablecer',
		resetOne: (label: string) => `Restablecer ${label.toLowerCase()}`,
		resetHint:
			'Restablece el tamaño, el ángulo, la velocidad y la opacidad a como estaba la animación al colocarla. Su posición no cambia.',
	},

	memeboard: {
		title: 'Memeboard',
		newMeme: 'Nuevo meme',
		defaultName: (n: number) => `Meme ${n}`,
		stopAll: 'Parar todo',
		stopHint: (key: string) => `Para todos los memes. Atajo: ${key}`,
		empty: 'Aún no hay memes (｡•́︿•̀｡)',
		emptyHint:
			'Junta una imagen, GIF o vídeo con un sonido, elige cómo se mueve y dale un atajo.',
		gameNote:
			'Lo visual se ve sobre juegos en ventana o sin bordes. En pantalla completa exclusiva solo suena el audio.',
		rejected: (reason: string) => `El meme no se reprodujo: ${reason}`,
		tabs: {
			memes: 'Memes',
			podium: 'Podio',
		},
		card: {
			test: 'Reproducir',
			edit: 'Editar',
			delete: 'Borrar',
			noHotkey: 'Sin atajo',
			conflict: 'Otra app ya usa este atajo',
			onlySound: 'Solo sonido',
			enlarge: 'Ver en grande',
			closeHint: 'Haz clic en cualquier sitio o pulsa Esc para cerrar',
			deleteConfirm: {
				title: (name: string) => `¿Borrar «${name}»?`,
				body: 'Se borra el meme; su imagen y su sonido siguen en la biblioteca.',
				confirm: 'Borrar meme',
			},
		},
		editor: {
			titleNew: 'Nuevo meme',
			titleEdit: 'Editar meme',
			name: 'Nombre',
			visual: 'Multimedia',
			sound: 'Sonido',
			none: 'Ninguno',
			animation: 'Animación',
			from: 'Entra por',
			anchor: 'Aparece en',
			options: 'Opciones de la animación',
			playback: 'Configuración general',
			monitor: 'Monitor',
			monitorName: (name: string, w: number, h: number) =>
				`${name} (${w}×${h})`,
			size: 'Tamaño',
			motionSpeed: 'Velocidad de la animación',
			playbackSpeed: 'Velocidad de reproducción',
			time: 'Tiempo',
			timeInfo: (maxSeconds: number) =>
				`Cuánto dura el meme, ${maxSeconds} s como máximo. Por defecto lo que dure su sonido. Un tiempo mayor lo repite.`,
			volume: 'Volumen',
			xAt: 'X',
			yAt: 'Y',
			positionAt: 'Posición',
			randomAt: 'Posición al azar',
			pxOf: (px: number, of: number) => `${px} px de ${of}`,
			hotkey: 'Atajo',
			hotkeyPlaceholder: 'Haz clic y pulsa las teclas',
			hotkeyListening: 'Pulsa las teclas…',
			hotkeyClear: 'Quitar atajo',
			hotkeyHint:
				'Usa Ctrl + AltGr (o Ctrl + Alt) con una tecla, o Win con un número.',
			hotkeyWinNote:
				'Mientras un meme lo tenga, Win + este número ya no abre esa app anclada de la barra de tareas.',
			preview: 'Vista previa',
			save: 'Guardar meme',
			needsMedia: 'Elige antes una imagen o un sonido.',
		},
		behaviour: {
			cooldown: 'Cooldown del meme',
			noWait: 'Ninguno',
			refire: 'Si lo pulsas mientras suena',
			refires: {
				restart: 'Empieza de nuevo',
				stack: 'Suma otro encima',
				ignore: 'Ignora la pulsación',
			},
			stackLimited:
				'Los ajustes de la Memeboard permiten solo 1 meme a la vez (Memes a la vez), así que cada pulsación sustituye a la anterior. Súbelo allí para apilar.',
			pitch: 'Tono al azar en cada uso',
			pitchRange: 'Variación',
		},
		styles: {
			load: 'Cargar un estilo guardado…',
			none: 'Aún no hay estilos guardados',
			saveCurrent: 'Guardar estilo',
			name: 'Nombre del estilo',
			save: 'Guardar',
			delete: 'Borrar este estilo',
		},
		options: {
			popIn: 'Tiempo de entrada',
			popOut: 'Tiempo de salida',
			intensity: 'Intensidad',
			dvdColors: 'Cambiar de color en cada rebote',
			partyCount: 'Pop-ups',
			partyMix: 'Hecho de',
			partyMixes: { random: 'Memes al azar', same: 'Copias de este meme' },
			bounceHeight: 'Altura del salto',
			bounceHop: 'Duración del salto',
			bounceSquash: 'Aplastado al caer',
			partyInfo:
				'Pop-ups diminutos por toda la pantalla: tus memes guardados al azar, o copias de este. Su sonido suena como siempre.',
			corner: 'Esquina',
			margin: 'Margen con los bordes',
			comboStep: 'Las llamas crecen cada',
			comboHits: (n: number) => `${n} pulsaciones`,
			comboInfo:
				'Cuánto dura el combo tras la última pulsación. Cada pulsación dentro de este tiempo suma uno, hasta 99; sin pulsar, las llamas se apagan y el meme se desvanece.',
		},
		infoLabel: 'Más información',
		animations: {
			pop: 'Aparecer de golpe',
			static: 'Estático',
			dvd_bounce: 'Rebote DVD',
			bounce: 'Rebotar',
			shake: 'Temblar',
			cross: 'Cruzar la pantalla',
			fall: 'Caer',
			path: 'Trayectoria grabada',
			party: 'Fiesta',
			combo: 'Combo',
		},
		corners: {
			top_left: 'Arriba izquierda',
			top_right: 'Arriba derecha',
			bottom_left: 'Abajo izquierda',
			bottom_right: 'Abajo derecha',
		},
		sides: {
			left: 'Izquierda',
			right: 'Derecha',
			top: 'Arriba',
			bottom: 'Abajo',
			random: 'Al azar',
		},
		anchors: {
			cursor: 'Cursor',
			center: 'Centro',
			random: 'Aleatorio',
			fixed: 'Punto exacto',
		},
		spot: {
			title: 'Haz clic donde quieres que aparezca',
			coords: (x: number, y: number) => `${x} × ${y} px`,
			done: 'Usar este punto',
			choose: 'Elegir en la pantalla',
			at: (x: number, y: number) => `En ${x} × ${y} px`,
		},
		trim: {
			play: 'Reproducir la parte',
			pause: 'Pausar',
			bigger: 'Ver en grande',
			smaller: 'Volver al editor',
			start: 'Inicio de la parte',
			end: 'Final de la parte',
			range: (from: string, to: string) => `${from} – ${to} · `,
			whole: 'Reproducir el vídeo entero',
		},
		refusals: {
			invalid: 'Esa tecla no puede ser un atajo.',
			needs_modifier:
				'Añade más modificadores: letras y números necesitan dos de Ctrl, Alt y Shift.',
			reserved: 'Windows u otras apps usan ese atajo.',
			duplicate: 'Otro meme o el atajo de Parar todo ya lo usa.',
			limit: 'Los 10 atajos están ocupados.',
		},
		path: {
			draw: 'Mantén el clic en la vista previa y muévete para dibujar la trayectoria.',
			clear: 'Borrar trayectoria',
			points: (n: number) => `${n} puntos`,
			none: 'Aún no hay trayectoria dibujada.',
		},
		podium: {
			empty: 'Reproduce unos memes y los más usados subirán aquí.',
			plays: (n: number) => (n === 1 ? '1 vez' : `${n} veces`),
		},
		settings: {
			section: 'Memeboard',
			output: {
				label: 'Salida de sonido',
				hint: 'Elige un cable virtual (VB-Cable) para mandar los memes a un chat de voz como tu micrófono. Ambos los mantiene también en tus altavoces.',
				default: 'Altavoces por defecto',
				both: (name: string) => `Altavoces + ${name}`,
			},
			volume: { label: 'Volumen de los memes' },
			concurrent: {
				label: 'Memes a la vez',
				hint: 'Hasta 10, si la memoria lo permite.',
			},
			stopHotkey: {
				label: 'Atajo de Parar todo',
				hint: 'Para todos los sonidos y limpia la pantalla.',
			},
		},
	},

	party: {
		title: 'Party',
		unavailable: 'Party necesita la versión de KawaGIIF con Discord.',
		hero: {
			title: 'Que tu llamada lance memes en tu pantalla',
			pitch:
				'Conecta Discord y tus amigos de la llamada eligen memes de tu Memeboard. Tú decides quién puede.',
			steps: [
				'Activa compartir y entra en una llamada de voz',
				'Tus amigos se unen desde tu perfil de Discord o desde su Party',
				'Eligen un meme, salta en tu pantalla y la llamada lo oye',
			],
			connect: 'Conectar con Discord',
			connecting: 'Esperando a Discord…',
			retry: 'Reintentar',
			joinWaiting: 'Un amigo te ha invitado: conéctate para unirte.',
		},
		connectedAs: (name: string) => `Conectado como ${name}`,
		signOut: 'Cerrar sesión',
		yours: 'Tu party',
		sharing: {
			label: 'Dejar que mis amigos lancen mis memes',
			hint: 'Tus amigos de la llamada se unen y eligen un meme.',
		},
		sharingInfo:
			'El sonido llega a la llamada por la salida de sonido de la Memeboard (elige VB-Cable). La imagen solo se ve si compartes pantalla.',
		sharedCount: (shown: number, total: number) =>
			`${shown} de ${total} memes caben en la lista que ven tus amigos.`,
		limitNote:
			'De momento Discord limita el número de memes que se pueden invocar.',
		voice: {
			call: 'En tu llamada',
			none: 'No estás en una llamada de voz, así que nadie puede lanzar memes ahora.',
		},
		requests: 'Quieren lanzar tus memes',
		inCall: 'en tu llamada',
		notInCall: 'no está en tu llamada',
		asksToJoin: 'quiere unirse',
		answers: {
			call: 'Esta llamada',
			always: 'Siempre',
			deny: 'Denegar',
			block: 'Bloquear',
		},
		answerHints: {
			call: 'Permitido en esta llamada; en la siguiente volverá a pedirlo.',
			always: 'Permitido en cualquier llamada contigo.',
			deny: 'Ahora no. Puede volver a pedirlo.',
			block: 'No podrá volver a pedirlo.',
		},
		allowed: 'Permitidos',
		blocked: 'Bloqueados',
		modes: { eachCall: 'Pedir permiso', always: 'Siempre' },
		modeHint:
			'Pulsa para cambiar entre pedir permiso en cada llamada nueva y siempre.',
		approvedNow: 'Aprobado en esta llamada',
		forget: (name: string) => `Olvidar a ${name}`,
		unknownUser: (id: string) => `Usuario …${id.slice(-4)}`,
		nobody: 'Nadie todavía.',
		joined: 'Memeboards a las que te has unido',
		joinedEmpty:
			'Únete a la Memeboard de un amigo desde su perfil de Discord, o pide unirte desde tu lista de amigos.',
		boardOf: (name: string) => `Memes de ${name}`,
		fireHint: 'Pulsa un meme para lanzarlo en su pantalla.',
		boardEmpty: 'Todavía no tiene memes.',
		leave: 'Salir',
		friends: 'Amigos',
		friendsEmpty: 'Aquí salen tus amigos de Discord.',
		sharingNow: 'Compartiendo memes',
		online: 'En línea',
		offline: 'Desconectado',
		askToJoin: 'Pedir unirme',
		asked: 'Pedido',
		joinedBadge: 'Dentro',
		offlineCount: (n: number) => `${n} desconectados`,
		kinds: {
			gif: 'GIF',
			image: 'Imagen',
			video: 'Vídeo',
			audio: 'Solo sonido',
		},
		notices: {
			sent: 'Enviado',
			rate_limited:
				'Se ha alcanzado el límite de Discord para KawaGIIF. Inténtalo más tarde.',
			send_failed: 'No se ha podido enviar.',
			join_failed: 'No se ha podido entrar en esa Memeboard.',
			host_left: 'Tu amigo ha dejado de compartir sus memes.',
			login_failed: 'No se ha podido iniciar sesión con Discord.',
			host_failed: 'No se ha podido abrir tu Memeboard en Discord.',
			request_sent: 'Has pedido unirte. Esperando su respuesta.',
			request_failed: 'No se ha podido pedir unirte.',
		},
	},

	settings: {
		title: 'Ajustes',
		sections: {
			startup: { title: 'Arranque' },
			library: { title: 'Biblioteca' },
			appearance: { title: 'Apariencia' },
			motion: { title: 'Movimiento' },
			performance: { title: 'Rendimiento' },
		},
		launchOnStartup: {
			label: 'Iniciar con Windows',
			hint: 'Inicia KawaGIIF automáticamente al encender el equipo.',
		},
		startMinimized: {
			label: 'Iniciar minimizado en la bandeja del sistema',
			hint: 'No muestra el panel de control al iniciar.',
		},
		poolSize: {
			label: 'Animaciones simultáneas',
			hint:
				'KawaGIIF reserva 1 ventana por animación al iniciarse. ' +
				'Puedes aumentarlo para colocar más (entre 1 y 20). ' +
				'Surte efecto al reiniciar la app.',
		},
		confirmDelete: {
			label: 'Confirmar antes de eliminar archivos',
			hint: 'Pregunta antes de quitar un archivo de la biblioteca. Solo se elimina la copia de KawaGIIF, nunca tu original.',
		},
		openFolder: {
			label: 'Carpeta de la app',
			hint: 'Abre la carpeta con tu biblioteca, tus archivos y el archivo de ajustes.',
			button: 'Abrir carpeta',
		},
		language: {
			label: 'Idioma',
			hint: 'La ventana se recarga para cambiar de idioma.',
		},
		font: {
			label: 'Fuente de la interfaz',
			hint: 'Fuente y tamaño de texto de toda la app. El título y la pantalla de carga mantienen su propia fuente.',
			systemDefault: 'Predeterminada del sistema',
			search: 'Buscar fuentes',
			noMatches: 'Ninguna fuente coincide',
			sizeLabel: 'Tamaño del texto',
			sizes: {
				small: 'Pequeño',
				default: 'Predeterminado',
				large: 'Grande',
				larger: 'Muy grande',
			},
		},
		zoom: {
			label: 'Zoom de la interfaz',
			hint:
				'Hace todo más grande o más pequeño. ' +
				'Atajos: Ctrl + más, Ctrl + menos, Ctrl + 0 para restablecer, ' +
				'o Ctrl + rueda del ratón.',
			zoomIn: 'Acercar',
			zoomOut: 'Alejar',
			reset: 'Restablecer',
		},
		navAnimations: {
			label: 'Animaciones de navegación',
			hint: 'Las pantallas cambian al instante y la mascota se queda quieta cuando esta opción está desactivada.',
		},
		version: (version: string) => `KawaGIIF v${version}`,
		showMascot: {
			label: 'Mostrar mascota',
			hint: 'La chibi de Inicio, Ajustes, el Editor y la Biblioteca vacía.',
		},
		loadingIndicator: {
			label: 'Animación de carga',
			hint: 'Sustituye el recurso predeterminado que camina junto a la barra de carga por tu propio GIF, PNG o JPEG. Recomendado: cuadrado, 68x68 px.',
			choose: 'Elegir imagen…',
			reset: 'Restablecer imagen predeterminada',
			filter: 'Imagen',
			warning:
				'Esta imagen es grande o no es cuadrada. Se reducirá para que quepa, así que puede verse pequeña o borrosa.',
		},
		ram: {
			label: 'Memoria',
			system: 'Memoria del sistema',
			app: (mb: number) => `KawaGIIF usa unos ${mb} MB (estimado)`,
		},
	},
};
