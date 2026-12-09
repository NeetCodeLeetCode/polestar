'use strict';
// The game's AddOns list shows each addon's `## Title` and `## Notes`, and in
// a client language the `## Title-<locale>` and `## Notes-<locale>` beside
// them. These are the translations of every HopHopQuest addon's, written once
// here (AI translations, glossary: data/i18n/glossary; HopHopQuest, Codex
// and the names of people and projects are kept as they are).
//
//   tocLines(addon) -> ['## Title-deDE: ...', '## Notes-deDE: ...', ...]
//     for every client locale (CLIENT_LOCALE_CODES order). addon: the folder name;
//     the language folders HopHopQuest_<locale> name their own language.
//   languageAddon(locale) -> 'HopHopQuest_<locale>': our guides' texts
//     (Texts.lua) and the game's names (Names.lua) in that language, one
//     load-on-demand folder (rust/crates/forge-guide/src/toc.rs is the twin)
//   languageToc(locale, iface, version) -> its TOC, written alike by
//     `forge guide compile` and `forge data names`
//   retiredLanguageAddons(locale) -> the two folders it replaced (0.3.0)
// The TOCs in the repository carry these lines as they are; the generated
// ones (Codex, QuestDB, ItemDB, Guides, the language folders) get them from their
// builders. tests/i18n-toc.test.js checks every TOC under addon/.

const { LOCALES, CLIENT_LOCALE_CODES: LOCALE_CODES } = require('./locales');
const { GENERATED_MARKER } = require('../pack/format');

const TEXT = {
	HopHopQuest: {
		title: { deDE: 'HopHopQuest', esES: 'HopHopQuest', esMX: 'HopHopQuest', frFR: 'HopHopQuest', koKR: 'HopHopQuest', ptBR: 'HopHopQuest', ruRU: 'HopHopQuest', zhCN: 'HopHopQuest', zhTW: 'HopHopQuest' },
		notes: {
			deDE: 'Leveling-Guides für World of Warcraft: Forever.',
			esES: 'Guías para subir de nivel en World of Warcraft: Forever.',
			esMX: 'Guías para subir de nivel en World of Warcraft: Forever.',
			frFR: 'Guides de montée en niveau pour World of Warcraft: Forever.',
			koKR: 'World of Warcraft: Forever 레벨업 가이드.',
			ptBR: 'Guias de evolução para World of Warcraft: Forever.',
			ruRU: 'Гайды по прокачке для World of Warcraft: Forever.',
			zhCN: '魔兽世界：Forever 练级指南。',
			zhTW: 'World of Warcraft: Forever 的升級指南。',
		},
	},
	HopHopQuest_Codex: {
		title: { deDE: 'HopHopQuest Codex', esES: 'HopHopQuest Codex', esMX: 'HopHopQuest Codex', frFR: 'HopHopQuest Codex', koKR: 'HopHopQuest Codex', ptBR: 'HopHopQuest Codex', ruRU: 'HopHopQuest Codex', zhCN: 'HopHopQuest Codex', zhTW: 'HopHopQuest Codex' },
		notes: {
			deDE: 'Teil von HopHopQuest: Gegenstände, Reittiere, Haustiere, NPCs, Quests und wo man sie bekommt, Dungeons und Rares, für Nachschlagen, Dungeons und Rares. Wird bei Bedarf geladen.',
			esES: 'Parte de HopHopQuest: objetos, monturas, mascotas, PNJ, misiones y dónde conseguirlos, mazmorras y raros, para Buscador, Mazmorras y Raros. Se carga bajo demanda.',
			esMX: 'Parte de HopHopQuest: objetos, monturas, mascotas, PNJ, misiones y dónde conseguirlos, calabozos y raros, para Buscador, Calabozos y Raros. Se carga bajo demanda.',
			frFR: 'Fait partie de HopHopQuest : objets, montures, mascottes, PNJ, quêtes et où les obtenir, donjons et rares, pour Recherche, Donjons et Rares. Chargé à la demande.',
			koKR: 'HopHopQuest의 일부: 아이템, 탈것, 애완동물, NPC, 퀘스트와 얻는 곳, 던전과 희귀 몬스터. 찾아보기, 던전, 희귀에서 씁니다. 필요할 때 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: itens, montarias, mascotes, PNJs, missões e onde obtê-los, masmorras e raros, para Consulta, Masmorras e Raros. Carregado sob demanda.',
			ruRU: 'Часть HopHopQuest: предметы, транспорт, питомцы, NPC, задания и где их получить, подземелья и редкие существа для разделов «Поиск», «Подземелья» и «Редкие». Загружается по требованию.',
			zhCN: 'HopHopQuest 的组成部分：物品、坐骑、宠物、NPC、任务及其获取途径、地下城和稀有怪物，供查询、地下城和稀有页面使用。按需加载。',
			zhTW: 'HopHopQuest 的一部分：物品、坐騎、寵物、NPC、任務及其取得方式、地城與稀有怪物，供查詢、地城與稀有頁面使用。按需載入。',
		},
	},
	HopHopQuest_Guides: {
		title: { deDE: 'HopHopQuest Guides', esES: 'HopHopQuest: guías', esMX: 'HopHopQuest: guías', frFR: 'HopHopQuest : guides', koKR: 'HopHopQuest 가이드', ptBR: 'HopHopQuest: guias', ruRU: 'HopHopQuest: гайды', zhCN: 'HopHopQuest 指南', zhTW: 'HopHopQuest 指南' },
		notes: {
			deDE: 'Leveling-, Berufs-, Ruf- und Sammel-Guides für HopHopQuest.',
			esES: 'Guías de subida de nivel, profesiones, reputación y coleccionables para HopHopQuest.',
			esMX: 'Guías de subida de nivel, profesiones, reputación y coleccionables para HopHopQuest.',
			frFR: 'Guides de montée en niveau, de métiers, de réputation et de collection pour HopHopQuest.',
			koKR: 'HopHopQuest용 레벨업, 전문 기술, 평판, 수집품 가이드.',
			ptBR: 'Guias de evolução, profissões, reputação e colecionáveis para o HopHopQuest.',
			ruRU: 'Гайды по прокачке, профессиям, репутации и коллекциям для HopHopQuest.',
			zhCN: 'HopHopQuest 的练级、专业、声望和收藏指南。',
			zhTW: 'HopHopQuest 的升級、專業、聲望與收藏指南。',
		},
	},
	HopHopQuest_Guides_Alliance: {
		title: { deDE: 'HopHopQuest Guides (Allianz)', esES: 'HopHopQuest: guías (Alianza)', esMX: 'HopHopQuest: guías (Alianza)', frFR: 'HopHopQuest : guides (Alliance)', koKR: 'HopHopQuest 가이드 (얼라이언스)', ptBR: 'HopHopQuest: guias (Aliança)', ruRU: 'HopHopQuest: гайды (Альянс)', zhCN: 'HopHopQuest 指南（联盟）', zhTW: 'HopHopQuest 指南（聯盟）' },
		notes: {
			deDE: 'Guides von HopHopQuest für Charaktere der Allianz, mit den Laufwegen jedes Volkes. Wird bei Bedarf geladen.',
			esES: 'Guías de HopHopQuest para personajes de la Alianza, con los recorridos de cada raza. Se carga bajo demanda.',
			esMX: 'Guías de HopHopQuest para personajes de la Alianza, con los recorridos de cada raza. Se carga bajo demanda.',
			frFR: 'Guides de HopHopQuest pour les personnages de l\'Alliance, avec les trajets de chaque race. Chargé à la demande.',
			koKR: '얼라이언스 캐릭터를 위한 HopHopQuest 가이드와 종족별 도보 경로. 필요할 때 불러옵니다.',
			ptBR: 'Guias do HopHopQuest para personagens da Aliança, com os trajetos de cada raça. Carregado sob demanda.',
			ruRU: 'Гайды HopHopQuest для персонажей Альянса с пешими маршрутами каждой расы. Загружается по требованию.',
			zhCN: 'HopHopQuest 的联盟角色指南，含各种族的步行路线。按需加载。',
			zhTW: 'HopHopQuest 的聯盟角色指南，含各種族的步行路線。按需載入。',
		},
	},
	HopHopQuest_Guides_Horde: {
		title: { deDE: 'HopHopQuest Guides (Horde)', esES: 'HopHopQuest: guías (Horda)', esMX: 'HopHopQuest: guías (Horda)', frFR: 'HopHopQuest : guides (Horde)', koKR: 'HopHopQuest 가이드 (호드)', ptBR: 'HopHopQuest: guias (Horda)', ruRU: 'HopHopQuest: гайды (Орда)', zhCN: 'HopHopQuest 指南（部落）', zhTW: 'HopHopQuest 指南（部落）' },
		notes: {
			deDE: 'Guides von HopHopQuest für Charaktere der Horde, mit den Laufwegen jedes Volkes. Wird bei Bedarf geladen.',
			esES: 'Guías de HopHopQuest para personajes de la Horda, con los recorridos de cada raza. Se carga bajo demanda.',
			esMX: 'Guías de HopHopQuest para personajes de la Horda, con los recorridos de cada raza. Se carga bajo demanda.',
			frFR: 'Guides de HopHopQuest pour les personnages de la Horde, avec les trajets de chaque race. Chargé à la demande.',
			koKR: '호드 캐릭터를 위한 HopHopQuest 가이드와 종족별 도보 경로. 필요할 때 불러옵니다.',
			ptBR: 'Guias do HopHopQuest para personagens da Horda, com os trajetos de cada raça. Carregado sob demanda.',
			ruRU: 'Гайды HopHopQuest для персонажей Орды с пешими маршрутами каждой расы. Загружается по требованию.',
			zhCN: 'HopHopQuest 的部落角色指南，含各种族的步行路线。按需加载。',
			zhTW: 'HopHopQuest 的部落角色指南，含各種族的步行路線。按需載入。',
		},
	},
	HopHopQuest_ItemDB: {
		title: { deDE: 'HopHopQuest Gegenstandsdaten', esES: 'HopHopQuest: datos de objetos', esMX: 'HopHopQuest: datos de objetos', frFR: 'HopHopQuest : données d\'objets', koKR: 'HopHopQuest 아이템 데이터', ptBR: 'HopHopQuest: dados de itens', ruRU: 'HopHopQuest: данные предметов', zhCN: 'HopHopQuest 物品数据', zhTW: 'HopHopQuest 物品資料' },
		notes: {
			deDE: 'Gegenstandswerte für HopHopQuests Ausrüstungsratschläge. Wird bei Bedarf geladen.',
			esES: 'Estadísticas de objetos para los consejos de equipo de HopHopQuest. Se carga bajo demanda.',
			esMX: 'Estadísticas de objetos para los consejos de equipo de HopHopQuest. Se carga bajo demanda.',
			frFR: 'Caractéristiques des objets pour les conseils d\'équipement de HopHopQuest. Chargé à la demande.',
			koKR: 'HopHopQuest 장비 조언에 쓰는 아이템 능력치. 필요할 때 불러옵니다.',
			ptBR: 'Atributos de itens para as dicas de equipamento do HopHopQuest. Carregado sob demanda.',
			ruRU: 'Характеристики предметов для советов HopHopQuest по снаряжению. Загружается по требованию.',
			zhCN: 'HopHopQuest 装备建议所用的物品属性。按需加载。',
			zhTW: 'HopHopQuest 裝備建議所用的物品屬性。按需載入。',
		},
	},
	HopHopQuest_Nav: {
		title: { deDE: 'HopHopQuest Navigation', esES: 'HopHopQuest: navegación', esMX: 'HopHopQuest: navegación', frFR: 'HopHopQuest : navigation', koKR: 'HopHopQuest 길찾기', ptBR: 'HopHopQuest: navegação', ruRU: 'HopHopQuest: навигация', zhCN: 'HopHopQuest 导航', zhTW: 'HopHopQuest 導航' },
		notes: {
			deDE: 'Teil von HopHopQuest: Laufwege für den Pfeil, mit HopHopQuests eigener Wegfindung, entstanden aus der Wegfindung von Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, mit seiner Erlaubnis verwendet). Wird bei Bedarf geladen.',
			esES: 'Parte de HopHopQuest: rutas a pie para la flecha, con el cálculo de rutas propio de HopHopQuest, que partió del de Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, usado con su permiso). Se carga bajo demanda.',
			esMX: 'Parte de HopHopQuest: rutas a pie para la flecha, con el cálculo de rutas propio de HopHopQuest, que partió del de Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, usado con su permiso). Se carga bajo demanda.',
			frFR: 'Fait partie de HopHopQuest : itinéraires à pied pour la flèche, calculés par le routeur de HopHopQuest, issu de celui de Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, utilisé avec sa permission). Chargé à la demande.',
			koKR: 'HopHopQuest의 일부: 화살표용 도보 경로. Shortest Path Forever의 길찾기(Cillian Berragan, github.com/cjber/shortest-path-forever, 허락을 받아 사용)에서 출발한 HopHopQuest 자체 길찾기를 씁니다. 필요할 때 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: rotas a pé para a seta, com o cálculo de rotas próprio do HopHopQuest, que partiu do Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, usado com permissão dele). Carregado sob demanda.',
			ruRU: 'Часть HopHopQuest: пешие маршруты для стрелки, построенные собственным алгоритмом HopHopQuest, выросшим из алгоритма Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, используется с его разрешения). Загружается по требованию.',
			zhCN: 'HopHopQuest 的组成部分：为箭头提供步行路线，采用 HopHopQuest 自己的寻路，源自 Shortest Path Forever 的寻路（Cillian Berragan，github.com/cjber/shortest-path-forever，经其许可使用）。按需加载。',
			zhTW: 'HopHopQuest 的一部分：為箭頭提供步行路線，採用 HopHopQuest 自己的尋路，源自 Shortest Path Forever 的尋路（Cillian Berragan，github.com/cjber/shortest-path-forever，經其許可使用）。按需載入。',
		},
	},
	HopHopQuest_Options: {
		title: { deDE: 'HopHopQuest-Einstellungen', esES: 'HopHopQuest: configuración', esMX: 'HopHopQuest: configuración', frFR: 'HopHopQuest : réglages', koKR: 'HopHopQuest 설정', ptBR: 'HopHopQuest: configurações', ruRU: 'HopHopQuest: настройки', zhCN: 'HopHopQuest 设置', zhTW: 'HopHopQuest 設定' },
		notes: {
			deDE: 'Teil von HopHopQuest: das Einstellungsfenster, seine Darstellungsseiten und ihre Vorschauen. Wird geladen, wenn du die Einstellungen öffnest.',
			esES: 'Parte de HopHopQuest: la ventana de configuración, sus páginas de aspecto y sus vistas previas. Se carga al abrir la configuración.',
			esMX: 'Parte de HopHopQuest: la ventana de configuración, sus páginas de aspecto y sus vistas previas. Se carga al abrir la configuración.',
			frFR: 'Fait partie de HopHopQuest : la fenêtre des réglages, ses pages d\'apparence et leurs aperçus. Chargé à l\'ouverture des réglages.',
			koKR: 'HopHopQuest의 일부: 설정 창과 모양 페이지, 그 미리 보기. 설정을 열 때 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: a janela de configurações, suas páginas de aparência e as prévias delas. Carregado ao abrir as configurações.',
			ruRU: 'Часть HopHopQuest: окно настроек, его страницы оформления и их предпросмотр. Загружается при открытии настроек.',
			zhCN: 'HopHopQuest 的组成部分：设置窗口、外观页面及其预览。打开设置时加载。',
			zhTW: 'HopHopQuest 的一部分：設定視窗、外觀頁面及其預覽。開啟設定時載入。',
		},
	},
	// The quest-log modes (#3701): Free mode and the finished-quest guide's planner, loaded when one opens.
	HopHopQuest_FreeMode: {
		title: { deDE: 'HopHopQuest-Freimodus', esES: 'HopHopQuest: modo libre', esMX: 'HopHopQuest: modo libre', frFR: 'HopHopQuest : mode libre', koKR: 'HopHopQuest 자유 모드', ptBR: 'HopHopQuest: modo livre', ruRU: 'HopHopQuest: свободный режим', zhCN: 'HopHopQuest 自由模式', zhTW: 'HopHopQuest 自由模式' },
		notes: {
			deDE: 'Teil von HopHopQuest: der Freimodus, deine eigenen Quests als Guide, und der Guide zum Abgeben erledigter Quests. Wird geladen, wenn einer davon geöffnet wird.',
			esES: 'Parte de HopHopQuest: el modo libre, tus propias misiones como guía, y la guía para entregar tus misiones completadas. Se carga al abrir uno de ellos.',
			esMX: 'Parte de HopHopQuest: el modo libre, tus propias misiones como guía, y la guía para entregar tus misiones terminadas. Se carga al abrir uno de ellos.',
			frFR: 'Fait partie de HopHopQuest : le mode libre, vos propres quêtes comme guide, et le guide pour rendre vos quêtes terminées. Chargé à l\'ouverture de l\'un d\'eux.',
			koKR: 'HopHopQuest의 일부: 자유 모드(내가 받은 퀘스트를 가이드로)와 완료한 퀘스트 제출 가이드. 둘 중 하나를 열 때 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: o modo livre, suas próprias missões como guia, e o guia para entregar suas missões concluídas. Carregado ao abrir um deles.',
			ruRU: 'Часть HopHopQuest: свободный режим, ваши собственные задания как гайд, и гайд для сдачи выполненных заданий. Загружается при открытии одного из них.',
			zhCN: 'HopHopQuest 的组成部分：自由模式（把你自己的任务当作指南）和交还已完成任务的指南。打开其中之一时加载。',
			zhTW: 'HopHopQuest 的一部分：自由模式（把你自己的任務當作指南）和繳交已完成任務的指南。開啟其中之一時載入。',
		},
	},
	// The session log (fork): a play session's routing reports in a saved file of its own, loaded when its switch is on.
	HopHopQuest_SessionLog: {
		title: { deDE: 'HopHopQuest-Sitzungsprotokoll', esES: 'HopHopQuest: registro de sesión', esMX: 'HopHopQuest: registro de sesión', frFR: 'HopHopQuest : journal de session', koKR: 'HopHopQuest 세션 기록', ptBR: 'HopHopQuest: registro de sessão', ruRU: 'HopHopQuest: журнал сеанса', zhCN: 'HopHopQuest 会话日志', zhTW: 'HopHopQuest 遊戲階段記錄' },
		notes: {
			deDE: 'Teil von HopHopQuest: speichert die Routenberichte einer Spielsitzung in einer eigenen Datei, ohne Charakternamen. Wird geladen, wenn sein Schalter an ist.',
			esES: 'Parte de HopHopQuest: guarda los informes de ruta de una sesión de juego en su propio archivo, sin nombres de personaje. Se carga cuando su interruptor está activado.',
			esMX: 'Parte de HopHopQuest: guarda los informes de ruta de una sesión de juego en su propio archivo, sin nombres de personaje. Se carga cuando su interruptor está activado.',
			frFR: 'Fait partie de HopHopQuest : garde les rapports d\'itinéraire d\'une session de jeu dans son propre fichier, sans nom de personnage. Chargé quand son interrupteur est activé.',
			koKR: 'HopHopQuest의 일부: 플레이 세션의 경로 보고서를 캐릭터 이름 없이 자체 저장 파일에 보관합니다. 스위치를 켜면 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: guarda os relatórios de rota de uma sessão de jogo em seu próprio arquivo, sem nomes de personagem. Carregado quando sua chave está ligada.',
			ruRU: 'Часть HopHopQuest: сохраняет отчёты о маршруте игрового сеанса в собственный файл, без имён персонажей. Загружается, когда его переключатель включён.',
			zhCN: 'HopHopQuest 的组成部分：把一次游戏会话的路线报告存入它自己的保存文件，不含角色名。开关打开时加载。',
			zhTW: 'HopHopQuest 的一部分：把一次遊戲階段的路線報告存入它自己的儲存檔，不含角色名稱。開關開啟時載入。',
		},
	},

	// The ground trail (#705): its painter and introduction, loaded when the trail is turned on or its introduction opens.
	HopHopQuest_GroundTrail: {
		title: { deDE: 'HopHopQuest-Bodenspur', esES: 'HopHopQuest: rastro en el suelo', esMX: 'HopHopQuest: rastro en el suelo', frFR: 'HopHopQuest : traînée au sol', koKR: 'HopHopQuest 지면 길잡이', ptBR: 'HopHopQuest: rastro no chão', ruRU: 'HopHopQuest: след на земле', zhCN: 'HopHopQuest 地面轨迹', zhTW: 'HopHopQuest 地面軌跡' },
		notes: {
			deDE: 'Teil von HopHopQuest: die Bodenspur, Funken vor dir entlang deiner Route. Wird geladen, wenn du sie einschaltest.',
			esES: 'Parte de HopHopQuest: el rastro en el suelo, destellos delante de ti a lo largo de tu ruta. Se carga al activarlo.',
			esMX: 'Parte de HopHopQuest: el rastro en el suelo, destellos delante de ti a lo largo de tu ruta. Se carga al activarlo.',
			frFR: 'Fait partie de HopHopQuest : la traînée au sol, des étincelles devant vous le long de votre itinéraire. Chargé quand vous l\'activez.',
			koKR: 'HopHopQuest의 일부: 지면 길잡이, 경로를 따라 앞쪽 바닥에 반짝임을 그립니다. 켤 때 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: o rastro no chão, brilhos à sua frente ao longo da rota. Carregado ao ativá-lo.',
			ruRU: 'Часть HopHopQuest: след на земле, искры впереди вдоль вашего маршрута. Загружается, когда вы его включаете.',
			zhCN: 'HopHopQuest 的组成部分：地面轨迹，沿你的路线在前方地面上闪烁。开启时加载。',
			zhTW: 'HopHopQuest 的一部分：地面軌跡，沿你的路線在前方地面上閃爍。開啟時載入。',
		},
	},

	// The group finder: players on the same quests, loaded while it is on.
	HopHopQuest_GroupFinder: {
		title: { deDE: 'HopHopQuest-Gruppensuche', esES: 'HopHopQuest: buscador de grupo', esMX: 'HopHopQuest: buscador de grupo', frFR: 'HopHopQuest : recherche de groupe', koKR: 'HopHopQuest 파티 찾기', ptBR: 'HopHopQuest: localizador de grupo', ruRU: 'HopHopQuest: поиск группы', zhCN: 'HopHopQuest 队伍查找', zhTW: 'HopHopQuest 隊伍搜尋' },
		notes: {
			deDE: 'Teil von HopHopQuest: findet Spieler, die es nutzen und an deinen Quests sind, um mit ihnen eine Gruppe zu bilden. Wird geladen, solange es eingeschaltet ist.',
			esES: 'Parte de HopHopQuest: encuentra a los jugadores que lo usan y hacen tus misiones, para agruparte con ellos. Se carga mientras está activado.',
			esMX: 'Parte de HopHopQuest: encuentra a los jugadores que lo usan y hacen tus misiones, para agruparte con ellos. Se carga mientras está activado.',
			frFR: 'Fait partie de HopHopQuest : trouve les joueurs qui l\'utilisent et font vos quêtes, pour grouper avec eux. Chargé tant qu\'il est activé.',
			koKR: 'HopHopQuest의 일부: 같은 퀘스트를 하는 HopHopQuest 사용자를 찾아 함께 파티를 맺습니다. 켜져 있는 동안 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: encontra os jogadores que o usam e fazem suas missões, para formar grupo com eles. Carregado enquanto estiver ativado.',
			ruRU: 'Часть HopHopQuest: находит игроков с HopHopQuest на ваших заданиях, чтобы собраться с ними в группу. Загружается, пока включён.',
			zhCN: 'HopHopQuest 的组成部分：寻找正在做你的任务、同样使用它的玩家，与他们组队。开启时加载。',
			zhTW: 'HopHopQuest 的一部分：尋找正在做你的任務、同樣使用它的玩家，與他們組隊。開啟時載入。',
		},
	},

	// The Language setting's early copy (HopHopQuest_Language): loaded before HopHopQuest, so its files load in that language.
	HopHopQuest_Language: {
		title: { deDE: 'HopHopQuest-Sprache', esES: 'HopHopQuest: idioma', esMX: 'HopHopQuest: idioma', frFR: 'HopHopQuest : langue', koKR: 'HopHopQuest 언어', ptBR: 'HopHopQuest: idioma', ruRU: 'HopHopQuest: язык', zhCN: 'HopHopQuest 语言', zhTW: 'HopHopQuest 語言' },
		notes: {
			deDE: 'Teil von HopHopQuest: hält die in den Einstellungen gewählte Sprache bereit, schon während HopHopQuest lädt, damit ganz HopHopQuest in ihr erscheint.',
			esES: 'Parte de HopHopQuest: guarda el idioma elegido en la configuración para que HopHopQuest lo lea ya al cargarse y se muestre entero en él.',
			esMX: 'Parte de HopHopQuest: guarda el idioma elegido en la configuración para que HopHopQuest lo lea ya al cargarse y se muestre entero en él.',
			frFR: 'Fait partie de HopHopQuest : garde la langue choisie dans les réglages pour que HopHopQuest la lise dès son chargement et s\'affiche entièrement dans cette langue.',
			koKR: 'HopHopQuest의 일부: 설정에서 고른 언어를 보관해 HopHopQuest가 불러오는 순간부터 읽게 하여, HopHopQuest 전체가 그 언어로 표시됩니다.',
			ptBR: 'Parte do HopHopQuest: guarda o idioma escolhido nas configurações para que o HopHopQuest o leia já ao carregar e apareça todo nele.',
			ruRU: 'Часть HopHopQuest: хранит язык, выбранный в настройках, чтобы HopHopQuest читал его уже при загрузке и весь отображался на нём.',
			zhCN: 'HopHopQuest 的组成部分：保存在设置中选择的语言，让 HopHopQuest 加载时就能读取，使整个 HopHopQuest 都以该语言显示。',
			zhTW: 'HopHopQuest 的一部分：保存在設定中選擇的語言，讓 HopHopQuest 載入時就能讀取，使整個 HopHopQuest 都以該語言顯示。',
		},
	},

	// HopHopQuest's eleven skins and the Atlas layout (one folder since 0.4.3, #3507): loaded with the first one used or listed.
	HopHopQuest_Skins: {
		title: { deDE: 'HopHopQuest-Skins', esES: 'HopHopQuest: aspectos', esMX: 'HopHopQuest: aspectos', frFR: 'HopHopQuest : skins', koKR: 'HopHopQuest 스킨', ptBR: 'HopHopQuest: aparências', ruRU: 'HopHopQuest: облики', zhCN: 'HopHopQuest 皮肤', zhTW: 'HopHopQuest 外觀主題' },
		notes: {
			deDE: 'Teil von HopHopQuest: seine elf Skins und das Atlas-Layout. Wird geladen, wenn du einen davon verwendest oder die Einstellungen sie auflisten.',
			esES: 'Parte de HopHopQuest: sus once aspectos y el diseño Atlas. Se carga al usar uno de ellos o cuando la configuración los muestra.',
			esMX: 'Parte de HopHopQuest: sus once aspectos y el diseño Atlas. Se carga al usar uno de ellos o cuando la configuración los muestra.',
			frFR: 'Fait partie de HopHopQuest : ses onze skins et la disposition Atlas. Chargé quand vous en utilisez un ou quand les réglages les affichent.',
			koKR: 'HopHopQuest의 일부: 스킨 열한 가지와 Atlas 레이아웃. 그중 하나를 쓰거나 설정에서 목록을 보일 때 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: suas onze aparências e o layout Atlas. Carregado ao usar uma delas ou quando as configurações as mostram.',
			ruRU: 'Часть HopHopQuest: его одиннадцать обликов и макет Atlas. Загружается, когда выбран один из них или когда настройки показывают их список.',
			zhCN: 'HopHopQuest 的组成部分：十一款皮肤和 Atlas 布局。使用其中之一或在设置中列出它们时加载。',
			zhTW: 'HopHopQuest 的一部分：十一款外觀主題與 Atlas 版面。使用其中之一或在設定中列出它們時載入。',
		},
	},
	HopHopQuest_QuestDB: {
		title: { deDE: 'HopHopQuest Quest-Datenbank', esES: 'HopHopQuest: base de datos de misiones', esMX: 'HopHopQuest: base de datos de misiones', frFR: 'HopHopQuest : base de données des quêtes', koKR: 'HopHopQuest 퀘스트 데이터베이스', ptBR: 'HopHopQuest: banco de dados de missões', ruRU: 'HopHopQuest: база заданий', zhCN: 'HopHopQuest 任务数据库', zhTW: 'HopHopQuest 任務資料庫' },
		notes: {
			deDE: 'Quest-, NPC-, Objekt- und Gegenstandsdaten für HopHopQuests Questmarkierungen und Tooltips. Wird bei Bedarf geladen.',
			esES: 'Datos de misiones, PNJ y objetos para los marcadores de misión y las descripciones emergentes de HopHopQuest. Se carga bajo demanda.',
			esMX: 'Datos de misiones, PNJ y objetos para los marcadores de misión y las descripciones emergentes de HopHopQuest. Se carga bajo demanda.',
			frFR: 'Données des quêtes, PNJ et objets pour les marqueurs de quête et les infobulles de HopHopQuest. Chargé à la demande.',
			koKR: 'HopHopQuest 퀘스트 표시와 툴팁에 쓰는 퀘스트, NPC, 물체, 아이템 데이터. 필요할 때 불러옵니다.',
			ptBR: 'Dados de missões, PNJs, objetos e itens para os marcadores de missão e as dicas do HopHopQuest. Carregado sob demanda.',
			ruRU: 'Данные заданий, NPC, объектов и предметов для меток заданий и подсказок HopHopQuest. Загружается по требованию.',
			zhCN: 'HopHopQuest 任务标记和鼠标提示所用的任务、NPC、物体和物品数据。按需加载。',
			zhTW: 'HopHopQuest 任務標記與滑鼠提示所用的任務、NPC、物件與物品資料。按需載入。',
		},
	},
	HopHopQuest_Recorder: {
		title: { deDE: 'HopHopQuest Recorder', esES: 'HopHopQuest Recorder', esMX: 'HopHopQuest Recorder', frFR: 'HopHopQuest : enregistreur', koKR: 'HopHopQuest 기록기', ptBR: 'HopHopQuest: gravador', ruRU: 'HopHopQuest: запись', zhCN: 'HopHopQuest 记录器', zhTW: 'HopHopQuest 記錄器' },
		notes: {
			deDE: 'Zeichnet beim Spielen Quests, Wege und Weltdaten auf, um HopHopQuest-Guides zu schreiben. /psrec',
			esES: 'Graba misiones, rutas y datos del mundo mientras juegas, para crear guías de HopHopQuest. /psrec',
			esMX: 'Graba misiones, rutas y datos del mundo mientras juegas, para crear guías de HopHopQuest. /psrec',
			frFR: 'Enregistre les quêtes, les trajets et les données du monde pendant que vous jouez, pour écrire des guides HopHopQuest. /psrec',
			koKR: '플레이하는 동안 퀘스트, 경로, 월드 데이터를 기록해 HopHopQuest 가이드 작성에 씁니다. /psrec',
			ptBR: 'Grava missões, rotas e dados do mundo enquanto você joga, para criar guias do HopHopQuest. /psrec',
			ruRU: 'Записывает задания, маршруты и данные мира во время игры, для создания гайдов HopHopQuest. /psrec',
			zhCN: '在游戏时记录任务、路线和世界数据，用于编写 HopHopQuest 指南。/psrec',
			zhTW: '在遊戲時記錄任務、路線與世界資料，用於撰寫 HopHopQuest 指南。/psrec',
		},
	},
	// The games to play on a flight (Maps/Arcade.lua): loaded the first time Play is pressed.
	HopHopQuest_Arcade: {
		title: { deDE: 'HopHopQuest Arcade', esES: 'HopHopQuest: arcade', esMX: 'HopHopQuest: arcade', frFR: 'HopHopQuest : arcade', koKR: 'HopHopQuest 아케이드', ptBR: 'HopHopQuest: arcade', ruRU: 'HopHopQuest: аркада', zhCN: 'HopHopQuest 街机', zhTW: 'HopHopQuest 街機' },
		notes: {
			deDE: 'Teil von HopHopQuest: Spiele zum Spielen während eines Flugs. Wird geladen, wenn du auf Spielen klickst.',
			esES: 'Parte de HopHopQuest: juegos para jugar durante un vuelo. Se carga cuando pulsas Jugar.',
			esMX: 'Parte de HopHopQuest: juegos para jugar durante un vuelo. Se carga cuando pulsas Jugar.',
			frFR: 'Fait partie de HopHopQuest : des jeux à jouer pendant un vol. Chargé quand vous cliquez sur Jouer.',
			koKR: 'HopHopQuest의 일부: 비행 중에 즐기는 게임. 플레이를 누르면 불러옵니다.',
			ptBR: 'Parte do HopHopQuest: jogos para jogar durante um voo. Carregado quando você clica em Jogar.',
			ruRU: 'Часть HopHopQuest: игры, чтобы поиграть в полёте. Загружается, когда вы нажимаете «Играть».',
			zhCN: 'HopHopQuest 的组成部分：飞行途中可玩的游戏。点击“开始游戏”时加载。',
			zhTW: 'HopHopQuest 的一部分：飛行途中可玩的遊戲。點擊「開始遊戲」時載入。',
		},
	},
	// HopHopQuest Diagnostics (a maintainer's addon): in the repository only, never in a release.
	HopHopQuest_Diagnostics: {
		title: { deDE: 'HopHopQuest: Diagnose', esES: 'HopHopQuest: diagnóstico', esMX: 'HopHopQuest: diagnóstico', frFR: 'HopHopQuest : diagnostic', koKR: 'HopHopQuest 진단', ptBR: 'HopHopQuest: diagnóstico', ruRU: 'HopHopQuest: диагностика', zhCN: 'HopHopQuest 诊断', zhTW: 'HopHopQuest 診斷' },
		notes: {
			deDE: 'Zeichnet während einer Spielsitzung Bildzeiten, CPU und Speicher jedes Addons, Garbage Collection und Spielereignisse auf, um die Ursache von Rucklern zu finden. /psdiag',
			esES: 'Registra durante una sesión de juego los tiempos de fotograma, la CPU y la memoria de cada addon, la recolección de basura y los eventos del juego, para encontrar la causa de los tirones. /psdiag',
			esMX: 'Registra durante una sesión de juego los tiempos de fotograma, la CPU y la memoria de cada addon, la recolección de basura y los eventos del juego, para encontrar la causa de los tirones. /psdiag',
			frFR: 'Enregistre pendant une session de jeu la durée des images, le processeur et la mémoire de chaque addon, le ramasse-miettes et les événements du jeu, pour trouver la cause des saccades. /psdiag',
			koKR: '플레이 세션 동안 프레임 시간, 애드온별 CPU와 메모리, 가비지 컬렉션, 게임 이벤트를 기록해 끊김의 원인을 찾습니다. /psdiag',
			ptBR: 'Grava durante uma sessão de jogo os tempos de quadro, a CPU e a memória de cada addon, a coleta de lixo e os eventos do jogo, para achar a causa dos travamentos. /psdiag',
			ruRU: 'Записывает за игровую сессию время кадров, процессор и память каждого аддона, сборку мусора и игровые события, чтобы найти причину подтормаживаний. /psdiag',
			zhCN: '在一次游戏过程中记录帧时间、每个插件的 CPU 和内存、垃圾回收和游戏事件，用于找出卡顿的原因。/psdiag',
			zhTW: '在一次遊戲過程中記錄影格時間、每個插件的 CPU 與記憶體、垃圾回收和遊戲事件，用於找出卡頓的原因。/psdiag',
		},
	},
	// The Skin API's example (docs/SKINS-API.md): in the repository only, never in a release.
	HopHopQuest_Skin_Example: {
		title: { deDE: 'HopHopQuest: Design-Beispiel', esES: 'HopHopQuest: tema de ejemplo', esMX: 'HopHopQuest: tema de ejemplo', frFR: "HopHopQuest : habillage d'exemple", koKR: 'HopHopQuest 스킨 예제', ptBR: 'HopHopQuest: tema de exemplo', ruRU: 'HopHopQuest: пример оформления', zhCN: 'HopHopQuest 皮肤示例', zhTW: 'HopHopQuest 皮膚範例' },
		notes: {
			deDE: 'Ein Beispiel-Design für HopHopQuest (Moonlit) für Design-Autoren. Nicht Teil von HopHopQuests Veröffentlichung.',
			esES: 'Un tema de ejemplo para HopHopQuest (Moonlit), para autores de temas. No forma parte de la versión de HopHopQuest.',
			esMX: 'Un tema de ejemplo para HopHopQuest (Moonlit), para autores de temas. No forma parte de la versión de HopHopQuest.',
			frFR: "Un habillage d'exemple pour HopHopQuest (Moonlit), pour les auteurs d'habillages. Ne fait pas partie de la version publiée de HopHopQuest.",
			koKR: '스킨 제작자를 위한 HopHopQuest 예제 스킨(Moonlit). HopHopQuest 배포판에는 포함되지 않습니다.',
			ptBR: 'Um tema de exemplo para o HopHopQuest (Moonlit), para autores de temas. Não faz parte da versão do HopHopQuest.',
			ruRU: 'Пример оформления для HopHopQuest (Moonlit) для авторов оформлений. Не входит в выпуск HopHopQuest.',
			zhCN: '供皮肤作者参考的 HopHopQuest 示例皮肤（Moonlit）。不属于 HopHopQuest 的发行版。',
			zhTW: '供皮膚作者參考的 HopHopQuest 範例皮膚（Moonlit）。不屬於 HopHopQuest 的發行版本。',
		},
	},
	HopHopQuest_trTR: {
		title: { deDE: 'HopHopQuest - Türkisch', esES: 'HopHopQuest - turco', esMX: 'HopHopQuest - turco', frFR: 'HopHopQuest - turc', koKR: 'HopHopQuest - 터키어', ptBR: 'HopHopQuest - turco', ruRU: 'HopHopQuest - турецкий', zhCN: 'HopHopQuest - 土耳其语', zhTW: 'HopHopQuest - 土耳其語' },
		notes: {
			deDE: 'Oberfläche und Guide-Texte für HopHopQuest. Sprache: Türkisch. Es gibt keinen türkischen Client: wird mit HopHopQuests Spracheinstellung gewählt, die Spielnamen bleiben die des Clients.',
			esES: 'Interfaz y textos de las guías de HopHopQuest. Idioma: turco. No hay cliente en turco: se elige con el ajuste de idioma de HopHopQuest y los nombres del juego siguen los del cliente.',
			esMX: 'Interfaz y textos de las guías de HopHopQuest. Idioma: turco. No hay cliente en turco: se elige con el ajuste de idioma de HopHopQuest y los nombres del juego siguen los del cliente.',
			frFR: 'Interface et textes des guides de HopHopQuest. Langue : turc. Il n\'y a pas de client turc : se choisit avec le réglage de langue de HopHopQuest, les noms du jeu restent ceux du client.',
			koKR: 'HopHopQuest 인터페이스와 가이드 텍스트. 언어: 터키어. 터키어 클라이언트가 없으므로 HopHopQuest의 언어 설정에서 선택하며, 게임 이름은 클라이언트의 이름을 따릅니다.',
			ptBR: 'Interface e textos dos guias do HopHopQuest. Idioma: turco. Não há cliente em turco: escolhido na configuração de idioma do HopHopQuest; os nomes do jogo continuam os do cliente.',
			ruRU: 'Интерфейс и тексты гайдов HopHopQuest. Язык: турецкий. Турецкого клиента нет: выбирается в настройке языка HopHopQuest, названия из игры остаются как в клиенте.',
			zhCN: 'HopHopQuest 的界面和指南文本。语言：土耳其语。没有土耳其语客户端：在 HopHopQuest 的语言设置中选择，游戏名称保持客户端的名称。',
			zhTW: 'HopHopQuest 的介面與指南文字。語言：土耳其語。沒有土耳其語用戶端：在 HopHopQuest 的語言設定中選擇，遊戲名稱保持用戶端的名稱。',
		},
	},
};

// The per-language folders: { title, notes } templates, %1 the locale code,
// %2 the folder's language in this language.
const LANGUAGE_PREFIX = 'HopHopQuest_';
const PER_LANGUAGE = {
	[LANGUAGE_PREFIX]: {
		deDE: ['HopHopQuest - %2', 'Guide-Texte und Spielnamen für HopHopQuest (Quests, NPCs, Objekte, Gegenstände, Instanzen und mehr). Sprache: %2. Wird bei Bedarf geladen, nur in einem Client dieser Sprache.'],
		esES: ['HopHopQuest - %2', 'Textos de las guías y nombres del juego para HopHopQuest (misiones, PNJ, objetos, instancias y más). Idioma: %2. Se carga bajo demanda solo en un cliente en ese idioma.'],
		esMX: ['HopHopQuest - %2', 'Textos de las guías y nombres del juego para HopHopQuest (misiones, PNJ, objetos, instancias y más). Idioma: %2. Se carga bajo demanda solo en un cliente en ese idioma.'],
		frFR: ['HopHopQuest - %2', 'Textes des guides et noms du jeu pour HopHopQuest (quêtes, PNJ, objets, instances et plus). Langue : %2. Chargé à la demande, uniquement sur un client dans cette langue.'],
		koKR: ['HopHopQuest - %2', 'HopHopQuest 가이드 텍스트와 게임 이름(퀘스트, NPC, 물체, 아이템, 인스턴스 등). 언어: %2. 해당 언어 클라이언트에서만 필요할 때 불러옵니다.'],
		ptBR: ['HopHopQuest - %2', 'Textos dos guias e nomes do jogo para o HopHopQuest (missões, PNJs, objetos, itens, instâncias e mais). Idioma: %2. Carregado sob demanda, só em um cliente nesse idioma.'],
		ruRU: ['HopHopQuest - %2', 'Тексты гайдов и названия из игры для HopHopQuest (задания, NPC, объекты, предметы, подземелья и другое). Язык: %2. Загружается по требованию, только в клиенте на этом языке.'],
		zhCN: ['HopHopQuest - %2', 'HopHopQuest 的指南文本和游戏名称（任务、NPC、物体、物品、副本等）。语言：%2。仅在该语言的客户端中按需加载。'],
		zhTW: ['HopHopQuest - %2', 'HopHopQuest 的指南文字與遊戲名稱（任務、NPC、物件、物品、副本等）。語言：%2。僅在該語言的用戶端中按需載入。'],
	},
};

// Each language's name in each language, as it reads after "Language:".
const LANGUAGE_NAMES = {
	deDE: { deDE: 'Deutsch', esES: 'Spanisch (Spanien)', esMX: 'Spanisch (Lateinamerika)', frFR: 'Französisch', koKR: 'Koreanisch', ptBR: 'Portugiesisch (Brasilien)', ruRU: 'Russisch', zhCN: 'Chinesisch (vereinfacht)', zhTW: 'Chinesisch (traditionell)' },
	esES: { deDE: 'alemán', esES: 'español (España)', esMX: 'español (Latinoamérica)', frFR: 'francés', koKR: 'coreano', ptBR: 'portugués (Brasil)', ruRU: 'ruso', zhCN: 'chino (simplificado)', zhTW: 'chino (tradicional)' },
	esMX: { deDE: 'alemán', esES: 'español (España)', esMX: 'español (Latinoamérica)', frFR: 'francés', koKR: 'coreano', ptBR: 'portugués (Brasil)', ruRU: 'ruso', zhCN: 'chino (simplificado)', zhTW: 'chino (tradicional)' },
	frFR: { deDE: 'allemand', esES: 'espagnol (Espagne)', esMX: 'espagnol (Amérique latine)', frFR: 'français', koKR: 'coréen', ptBR: 'portugais (Brésil)', ruRU: 'russe', zhCN: 'chinois (simplifié)', zhTW: 'chinois (traditionnel)' },
	koKR: { deDE: '독일어', esES: '스페인어(스페인)', esMX: '스페인어(중남미)', frFR: '프랑스어', koKR: '한국어', ptBR: '포르투갈어(브라질)', ruRU: '러시아어', zhCN: '중국어(간체)', zhTW: '중국어(번체)' },
	ptBR: { deDE: 'alemão', esES: 'espanhol (Espanha)', esMX: 'espanhol (América Latina)', frFR: 'francês', koKR: 'coreano', ptBR: 'português (Brasil)', ruRU: 'russo', zhCN: 'chinês (simplificado)', zhTW: 'chinês (tradicional)' },
	ruRU: { deDE: 'немецкий', esES: 'испанский (Испания)', esMX: 'испанский (Латинская Америка)', frFR: 'французский', koKR: 'корейский', ptBR: 'португальский (Бразилия)', ruRU: 'русский', zhCN: 'китайский (упрощенный)', zhTW: 'китайский (традиционный)' },
	zhCN: { deDE: '德语', esES: '西班牙语（西班牙）', esMX: '西班牙语（拉丁美洲）', frFR: '法语', koKR: '韩语', ptBR: '葡萄牙语（巴西）', ruRU: '俄语', zhCN: '简体中文', zhTW: '繁体中文' },
	zhTW: { deDE: '德語', esES: '西班牙語（西班牙）', esMX: '西班牙語（拉丁美洲）', frFR: '法語', koKR: '韓語', ptBR: '葡萄牙語（巴西）', ruRU: '俄語', zhCN: '簡體中文', zhTW: '繁體中文' },
};

// Our pack's race parts (HopHopQuest_Guides_<race file>: a race's class chains
// and the baked legs of the guides it may follow): { title, notes } templates,
// %2 the race in this language (the addon's own Locales/ names).
const RACE_PART_PREFIX = 'HopHopQuest_Guides_';
const PER_RACE = {
	deDE: ['HopHopQuest Guides (%2)', 'Leveling-Guides von HopHopQuest und ihre Laufwege für Charaktere der Rasse %2. Wird bei Bedarf geladen.'],
	esES: ['HopHopQuest: guías (%2)', 'Guías de subida de nivel de HopHopQuest y sus rutas a pie para personajes de la raza %2. Se carga bajo demanda.'],
	esMX: ['HopHopQuest: guías (%2)', 'Guías de subida de nivel de HopHopQuest y sus rutas a pie para personajes de la raza %2. Se carga bajo demanda.'],
	frFR: ['HopHopQuest : guides (%2)', 'Guides de montée en niveau de HopHopQuest et leurs trajets à pied pour les personnages de la race %2. Chargé à la demande.'],
	koKR: ['HopHopQuest 가이드 (%2)', '%2 캐릭터를 위한 HopHopQuest 레벨업 가이드와 도보 경로. 필요할 때 불러옵니다.'],
	ptBR: ['HopHopQuest: guias (%2)', 'Guias de evolução do HopHopQuest e suas rotas a pé para personagens da raça %2. Carregado sob demanda.'],
	ruRU: ['HopHopQuest: гайды (%2)', 'Гайды HopHopQuest по прокачке и их пешие маршруты для персонажей расы «%2». Загружается по требованию.'],
	zhCN: ['HopHopQuest 指南（%2）', 'HopHopQuest 为%2角色提供的练级指南及其步行路线。按需加载。'],
	zhTW: ['HopHopQuest 指南（%2）', 'HopHopQuest 為%2角色提供的升級指南及其步行路線。按需載入。'],
};
// Each race (by race file) in each language, as addon/HopHopQuest/Locales/ has it.
const RACE_NAMES = {
	deDE: { Human: 'Mensch', Orc: 'Orc', Dwarf: 'Zwerg', NightElf: 'Nachtelf', Scourge: 'Untoter', Tauren: 'Tauren', Gnome: 'Gnom', Troll: 'Troll', Skyborne: 'Himmelsgeborene' },
	esES: { Human: 'Humano', Orc: 'Orco', Dwarf: 'Enano', NightElf: 'Elfo de la noche', Scourge: 'No-muerto', Tauren: 'Tauren', Gnome: 'Gnomo', Troll: 'Trol', Skyborne: 'Cielonato' },
	esMX: { Human: 'Humano', Orc: 'Orco', Dwarf: 'Enano', NightElf: 'Elfo de la noche', Scourge: 'No-muerto', Tauren: 'Tauren', Gnome: 'Gnomo', Troll: 'Trol', Skyborne: 'Cielonato' },
	frFR: { Human: 'Humain', Orc: 'Orc', Dwarf: 'Nain', NightElf: 'Elfe de la nuit', Scourge: 'Mort-vivant', Tauren: 'Tauren', Gnome: 'Gnome', Troll: 'Troll', Skyborne: 'Éolide' },
	koKR: { Human: '인간', Orc: '오크', Dwarf: '드워프', NightElf: '나이트 엘프', Scourge: '언데드', Tauren: '타우렌', Gnome: '노움', Troll: '트롤', Skyborne: '스카이본' },
	ptBR: { Human: 'Humano', Orc: 'Orc', Dwarf: 'Anão', NightElf: 'Elfo Noturno', Scourge: 'Morto-vivo', Tauren: 'Tauren', Gnome: 'Gnomo', Troll: 'Troll', Skyborne: 'Celonato' },
	ruRU: { Human: 'Человек', Orc: 'Орк', Dwarf: 'Дворф', NightElf: 'Ночной эльф', Scourge: 'Нежить', Tauren: 'Таурен', Gnome: 'Гном', Troll: 'Тролль', Skyborne: 'Небеснорожденный' },
	zhCN: { Human: '人类', Orc: '兽人', Dwarf: '矮人', NightElf: '暗夜精灵', Scourge: '亡灵', Tauren: '牛头人', Gnome: '侏儒', Troll: '巨魔', Skyborne: '天裔' },
	zhTW: { Human: '人類', Orc: '獸人', Dwarf: '矮人', NightElf: '夜精靈', Scourge: '不死族', Tauren: '牛頭人', Gnome: '地精', Troll: '食人妖', Skyborne: '天裔精靈' },
};

// addon -> { [locale]: { title, notes } }
function tocText(addon) {
	const fixed = TEXT[addon];
	if (fixed) return Object.fromEntries(LOCALE_CODES.map((l) => [l, { title: fixed.title[l], notes: fixed.notes[l] }]));
	const race = addon.startsWith(RACE_PART_PREFIX) ? addon.slice(RACE_PART_PREFIX.length) : null;
	if (race && RACE_NAMES.deDE[race]) {
		const fill = (s, l) => s.replace('%2', RACE_NAMES[l][race]);
		return Object.fromEntries(LOCALE_CODES.map((l) => [l, { title: fill(PER_RACE[l][0], l), notes: fill(PER_RACE[l][1], l) }]));
	}
	for (const [prefix, templates] of Object.entries(PER_LANGUAGE)) {
		if (!addon.startsWith(prefix)) continue;
		const pack = addon.slice(prefix.length);
		if (!LOCALE_CODES.includes(pack)) break;
		const fill = (s, l) => s.replace('%1', pack).replace('%2', LANGUAGE_NAMES[l][pack]);
		return Object.fromEntries(LOCALE_CODES.map((l) => [l, { title: fill(templates[l][0], l), notes: fill(templates[l][1], l) }]));
	}
	throw new Error(`no AddOns-list translations for ${addon} (tools/lib/i18n/toc.js)`);
}

function tocLines(addon) {
	const text = tocText(addon);
	const out = [];
	for (const l of LOCALE_CODES) out.push(`## Title-${l}: ${text[l].title}`, `## Notes-${l}: ${text[l].notes}`);
	return out;
}

const languageAddon = (locale) => `${LANGUAGE_PREFIX}${locale}`;
const retiredLanguageAddons = (locale) => [`HopHopQuest_Guides_${locale}`, `HopHopQuest_Names_${locale}`];
// The language folder's files, in load order: every writer of the folder lists both.
const LANGUAGE_FILES = ['Names.lua', 'Texts.lua'];

function languageToc(locale, iface, version) {
	const language = LOCALES[locale].language;
	return `${[
		`## Interface: ${iface}`,
		`## Title: HopHopQuest - ${language}`,
		`## Notes: Guide texts and the game's names (quests, NPCs, objects, items, instances and more) in ${language} for HopHopQuest. Loaded on demand on a ${language} client.`,
		...tocLines(languageAddon(locale)),
		'## Author: HopHopQuest',
		`## Version: ${version}`,
		'## Category: HopHopQuest',
		'## Group: HopHopQuest',
		'## LoadOnDemand: 1',
		'## Dependencies: HopHopQuest',
		'## X-HopHopQuest-Texts: guides',
		`## X-HopHopQuest-Locale: ${locale}`,
		'## X-License: GPL-3.0-only',
		`# ${GENERATED_MARKER} (Texts.lua) and \`forge data names\` (Names.lua). Do not edit: rebuild with those commands.`,
		'',
		...LANGUAGE_FILES,
	].join('\n')}\n`;
}

module.exports = { tocText, tocLines, languageAddon, languageToc, retiredLanguageAddons, LANGUAGE_PREFIX, LANGUAGE_FILES, TOC_ADDONS: Object.keys(TEXT) };
