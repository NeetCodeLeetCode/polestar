//! Port of tools/lib/i18n/toc.js.
//!
//! The game's AddOns list shows each addon's `## Title` and `## Notes`, and in
//! a client language the `## Title-<locale>` and `## Notes-<locale>` beside
//! them. These are the translations of every HopHopQuest addon's, written once
//! here (AI translations, glossary: data/i18n/glossary; HopHopQuest, Codex
//! and the names of people and projects are kept as they are).
//!
//!   toc_lines(addon) -> ["## Title-deDE: ...", "## Notes-deDE: ...", ...]
//!     for every client locale (CLIENT_LOCALE_CODES order). addon: the folder name;
//!     the language folders HopHopQuest_<locale> name their own language.

use crate::locales::CLIENT_LOCALE_CODES;

/// Every HopHopQuest addon with fixed AddOns-list texts: (addon, titles, notes), each in CLIENT_LOCALE_CODES order.
static TEXT: &[(&str, [&str; 9], [&str; 9])] = &[
	(
		"HopHopQuest",
		["HopHopQuest", "HopHopQuest", "HopHopQuest", "HopHopQuest", "HopHopQuest", "HopHopQuest", "HopHopQuest", "HopHopQuest", "HopHopQuest"],
		[
			"Leveling-Guides für World of Warcraft: Forever.",
			"Guías para subir de nivel en World of Warcraft: Forever.",
			"Guías para subir de nivel en World of Warcraft: Forever.",
			"Guides de montée en niveau pour World of Warcraft: Forever.",
			"World of Warcraft: Forever 레벨업 가이드.",
			"Guias de evolução para World of Warcraft: Forever.",
			"Гайды по прокачке для World of Warcraft: Forever.",
			"魔兽世界：Forever 练级指南。",
			"World of Warcraft: Forever 的升級指南。",
		],
	),
	(
		"HopHopQuest_Codex",
		["HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex", "HopHopQuest Codex"],
		[
			"Teil von HopHopQuest: Gegenstände, Reittiere, Haustiere, NPCs, Quests und wo man sie bekommt, Dungeons und Rares, für Nachschlagen, Dungeons und Rares. Wird bei Bedarf geladen.",
			"Parte de HopHopQuest: objetos, monturas, mascotas, PNJ, misiones y dónde conseguirlos, mazmorras y raros, para Buscador, Mazmorras y Raros. Se carga bajo demanda.",
			"Parte de HopHopQuest: objetos, monturas, mascotas, PNJ, misiones y dónde conseguirlos, calabozos y raros, para Buscador, Calabozos y Raros. Se carga bajo demanda.",
			"Fait partie de HopHopQuest : objets, montures, mascottes, PNJ, quêtes et où les obtenir, donjons et rares, pour Recherche, Donjons et Rares. Chargé à la demande.",
			"HopHopQuest의 일부: 아이템, 탈것, 애완동물, NPC, 퀘스트와 얻는 곳, 던전과 희귀 몬스터. 찾아보기, 던전, 희귀에서 씁니다. 필요할 때 불러옵니다.",
			"Parte do HopHopQuest: itens, montarias, mascotes, PNJs, missões e onde obtê-los, masmorras e raros, para Consulta, Masmorras e Raros. Carregado sob demanda.",
			"Часть HopHopQuest: предметы, транспорт, питомцы, NPC, задания и где их получить, подземелья и редкие существа для разделов «Поиск», «Подземелья» и «Редкие». Загружается по требованию.",
			"HopHopQuest 的组成部分：物品、坐骑、宠物、NPC、任务及其获取途径、地下城和稀有怪物，供查询、地下城和稀有页面使用。按需加载。",
			"HopHopQuest 的一部分：物品、坐騎、寵物、NPC、任務及其取得方式、地城與稀有怪物，供查詢、地城與稀有頁面使用。按需載入。",
		],
	),
	(
		"HopHopQuest_Guides",
		["HopHopQuest Guides", "HopHopQuest: guías", "HopHopQuest: guías", "HopHopQuest : guides", "HopHopQuest 가이드", "HopHopQuest: guias", "HopHopQuest: гайды", "HopHopQuest 指南", "HopHopQuest 指南"],
		[
			"Leveling-, Berufs-, Ruf- und Sammel-Guides für HopHopQuest.",
			"Guías de subida de nivel, profesiones, reputación y coleccionables para HopHopQuest.",
			"Guías de subida de nivel, profesiones, reputación y coleccionables para HopHopQuest.",
			"Guides de montée en niveau, de métiers, de réputation et de collection pour HopHopQuest.",
			"HopHopQuest용 레벨업, 전문 기술, 평판, 수집품 가이드.",
			"Guias de evolução, profissões, reputação e colecionáveis para o HopHopQuest.",
			"Гайды по прокачке, профессиям, репутации и коллекциям для HopHopQuest.",
			"HopHopQuest 的练级、专业、声望和收藏指南。",
			"HopHopQuest 的升級、專業、聲望與收藏指南。",
		],
	),
	(
		"HopHopQuest_Guides_Alliance",
		["HopHopQuest Guides (Allianz)", "HopHopQuest: guías (Alianza)", "HopHopQuest: guías (Alianza)", "HopHopQuest : guides (Alliance)", "HopHopQuest 가이드 (얼라이언스)", "HopHopQuest: guias (Aliança)", "HopHopQuest: гайды (Альянс)", "HopHopQuest 指南（联盟）", "HopHopQuest 指南（聯盟）"],
		[
			"Guides von HopHopQuest für Charaktere der Allianz, mit den Laufwegen jedes Volkes. Wird bei Bedarf geladen.",
			"Guías de HopHopQuest para personajes de la Alianza, con los recorridos de cada raza. Se carga bajo demanda.",
			"Guías de HopHopQuest para personajes de la Alianza, con los recorridos de cada raza. Se carga bajo demanda.",
			"Guides de HopHopQuest pour les personnages de l'Alliance, avec les trajets de chaque race. Chargé à la demande.",
			"얼라이언스 캐릭터를 위한 HopHopQuest 가이드와 종족별 도보 경로. 필요할 때 불러옵니다.",
			"Guias do HopHopQuest para personagens da Aliança, com os trajetos de cada raça. Carregado sob demanda.",
			"Гайды HopHopQuest для персонажей Альянса с пешими маршрутами каждой расы. Загружается по требованию.",
			"HopHopQuest 的联盟角色指南，含各种族的步行路线。按需加载。",
			"HopHopQuest 的聯盟角色指南，含各種族的步行路線。按需載入。",
		],
	),
	(
		"HopHopQuest_Guides_Horde",
		["HopHopQuest Guides (Horde)", "HopHopQuest: guías (Horda)", "HopHopQuest: guías (Horda)", "HopHopQuest : guides (Horde)", "HopHopQuest 가이드 (호드)", "HopHopQuest: guias (Horda)", "HopHopQuest: гайды (Орда)", "HopHopQuest 指南（部落）", "HopHopQuest 指南（部落）"],
		[
			"Guides von HopHopQuest für Charaktere der Horde, mit den Laufwegen jedes Volkes. Wird bei Bedarf geladen.",
			"Guías de HopHopQuest para personajes de la Horda, con los recorridos de cada raza. Se carga bajo demanda.",
			"Guías de HopHopQuest para personajes de la Horda, con los recorridos de cada raza. Se carga bajo demanda.",
			"Guides de HopHopQuest pour les personnages de la Horde, avec les trajets de chaque race. Chargé à la demande.",
			"호드 캐릭터를 위한 HopHopQuest 가이드와 종족별 도보 경로. 필요할 때 불러옵니다.",
			"Guias do HopHopQuest para personagens da Horda, com os trajetos de cada raça. Carregado sob demanda.",
			"Гайды HopHopQuest для персонажей Орды с пешими маршрутами каждой расы. Загружается по требованию.",
			"HopHopQuest 的部落角色指南，含各种族的步行路线。按需加载。",
			"HopHopQuest 的部落角色指南，含各種族的步行路線。按需載入。",
		],
	),
	(
		"HopHopQuest_ItemDB",
		["HopHopQuest Gegenstandsdaten", "HopHopQuest: datos de objetos", "HopHopQuest: datos de objetos", "HopHopQuest : données d'objets", "HopHopQuest 아이템 데이터", "HopHopQuest: dados de itens", "HopHopQuest: данные предметов", "HopHopQuest 物品数据", "HopHopQuest 物品資料"],
		[
			"Gegenstandswerte für HopHopQuests Ausrüstungsratschläge. Wird bei Bedarf geladen.",
			"Estadísticas de objetos para los consejos de equipo de HopHopQuest. Se carga bajo demanda.",
			"Estadísticas de objetos para los consejos de equipo de HopHopQuest. Se carga bajo demanda.",
			"Caractéristiques des objets pour les conseils d'équipement de HopHopQuest. Chargé à la demande.",
			"HopHopQuest 장비 조언에 쓰는 아이템 능력치. 필요할 때 불러옵니다.",
			"Atributos de itens para as dicas de equipamento do HopHopQuest. Carregado sob demanda.",
			"Характеристики предметов для советов HopHopQuest по снаряжению. Загружается по требованию.",
			"HopHopQuest 装备建议所用的物品属性。按需加载。",
			"HopHopQuest 裝備建議所用的物品屬性。按需載入。",
		],
	),
	(
		"HopHopQuest_Nav",
		["HopHopQuest Navigation", "HopHopQuest: navegación", "HopHopQuest: navegación", "HopHopQuest : navigation", "HopHopQuest 길찾기", "HopHopQuest: navegação", "HopHopQuest: навигация", "HopHopQuest 导航", "HopHopQuest 導航"],
		[
			"Teil von HopHopQuest: Laufwege für den Pfeil, mit HopHopQuests eigener Wegfindung, entstanden aus der Wegfindung von Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, mit seiner Erlaubnis verwendet). Wird bei Bedarf geladen.",
			"Parte de HopHopQuest: rutas a pie para la flecha, con el cálculo de rutas propio de HopHopQuest, que partió del de Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, usado con su permiso). Se carga bajo demanda.",
			"Parte de HopHopQuest: rutas a pie para la flecha, con el cálculo de rutas propio de HopHopQuest, que partió del de Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, usado con su permiso). Se carga bajo demanda.",
			"Fait partie de HopHopQuest : itinéraires à pied pour la flèche, calculés par le routeur de HopHopQuest, issu de celui de Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, utilisé avec sa permission). Chargé à la demande.",
			"HopHopQuest의 일부: 화살표용 도보 경로. Shortest Path Forever의 길찾기(Cillian Berragan, github.com/cjber/shortest-path-forever, 허락을 받아 사용)에서 출발한 HopHopQuest 자체 길찾기를 씁니다. 필요할 때 불러옵니다.",
			"Parte do HopHopQuest: rotas a pé para a seta, com o cálculo de rotas próprio do HopHopQuest, que partiu do Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, usado com permissão dele). Carregado sob demanda.",
			"Часть HopHopQuest: пешие маршруты для стрелки, построенные собственным алгоритмом HopHopQuest, выросшим из алгоритма Shortest Path Forever (Cillian Berragan, github.com/cjber/shortest-path-forever, используется с его разрешения). Загружается по требованию.",
			"HopHopQuest 的组成部分：为箭头提供步行路线，采用 HopHopQuest 自己的寻路，源自 Shortest Path Forever 的寻路（Cillian Berragan，github.com/cjber/shortest-path-forever，经其许可使用）。按需加载。",
			"HopHopQuest 的一部分：為箭頭提供步行路線，採用 HopHopQuest 自己的尋路，源自 Shortest Path Forever 的尋路（Cillian Berragan，github.com/cjber/shortest-path-forever，經其許可使用）。按需載入。",
		],
	),
	(
		"HopHopQuest_Nav_EK",
		["HopHopQuest Navigation (Östliche Königreiche)", "HopHopQuest: navegación (Reinos del Este)", "HopHopQuest: navegación (Reinos del Este)", "HopHopQuest : navigation (Royaumes de l'Est)", "HopHopQuest 길찾기 (동부 왕국)", "HopHopQuest: navegação (Reinos do Leste)", "HopHopQuest: навигация (Восточные королевства)", "HopHopQuest 导航（东部王国）", "HopHopQuest 導航（東部王國）"],
		[
			"Laufkarten der Östlichen Königreiche für HopHopQuests Pfeil, aus Leffes Navigationskarten. Wird auf diesem Kontinent bei Bedarf geladen.",
			"Mapas a pie de los Reinos del Este para la flecha de HopHopQuest, a partir de los mapas de navegación de Leffe. Se carga bajo demanda en ese continente.",
			"Mapas a pie de los Reinos del Este para la flecha de HopHopQuest, a partir de los mapas de navegación de Leffe. Se carga bajo demanda en ese continente.",
			"Cartes de marche des Royaumes de l'Est pour la flèche de HopHopQuest, tirées des cartes de navigation de Leffe. Chargé à la demande sur ce continent.",
			"HopHopQuest 화살표용 동부 왕국 도보 지도. Leffe의 길찾기 지도에서 만들었습니다. 그 대륙에서 필요할 때 불러옵니다.",
			"Mapas a pé dos Reinos do Leste para a seta do HopHopQuest, a partir dos mapas de navegação do Leffe. Carregado sob demanda nesse continente.",
			"Пешие карты Восточных королевств для стрелки HopHopQuest, из навигационных карт Leffe. Загружается по требованию на этом континенте.",
			"HopHopQuest 箭头使用的东部王国步行地图，来自 Leffe 的导航地图。在该大陆上按需加载。",
			"HopHopQuest 箭頭使用的東部王國步行地圖，來自 Leffe 的導航地圖。在該大陸上按需載入。",
		],
	),
	(
		"HopHopQuest_Nav_Kalimdor",
		["HopHopQuest Navigation (Kalimdor)", "HopHopQuest: navegación (Kalimdor)", "HopHopQuest: navegación (Kalimdor)", "HopHopQuest : navigation (Kalimdor)", "HopHopQuest 길찾기 (칼림도어)", "HopHopQuest: navegação (Kalimdor)", "HopHopQuest: навигация (Калимдор)", "HopHopQuest 导航（卡利姆多）", "HopHopQuest 導航（卡林多）"],
		[
			"Laufkarten von Kalimdor für HopHopQuests Pfeil, aus Leffes Navigationskarten. Wird auf diesem Kontinent bei Bedarf geladen.",
			"Mapas a pie de Kalimdor para la flecha de HopHopQuest, a partir de los mapas de navegación de Leffe. Se carga bajo demanda en ese continente.",
			"Mapas a pie de Kalimdor para la flecha de HopHopQuest, a partir de los mapas de navegación de Leffe. Se carga bajo demanda en ese continente.",
			"Cartes de marche de Kalimdor pour la flèche de HopHopQuest, tirées des cartes de navigation de Leffe. Chargé à la demande sur ce continent.",
			"HopHopQuest 화살표용 칼림도어 도보 지도. Leffe의 길찾기 지도에서 만들었습니다. 그 대륙에서 필요할 때 불러옵니다.",
			"Mapas a pé de Kalimdor para a seta do HopHopQuest, a partir dos mapas de navegação do Leffe. Carregado sob demanda nesse continente.",
			"Пешие карты Калимдора для стрелки HopHopQuest, из навигационных карт Leffe. Загружается по требованию на этом континенте.",
			"HopHopQuest 箭头使用的卡利姆多步行地图，来自 Leffe 的导航地图。在该大陆上按需加载。",
			"HopHopQuest 箭頭使用的卡林多步行地圖，來自 Leffe 的導航地圖。在該大陸上按需載入。",
		],
	),
	(
		"HopHopQuest_Options",
		["HopHopQuest-Einstellungen", "HopHopQuest: configuración", "HopHopQuest: configuración", "HopHopQuest : réglages", "HopHopQuest 설정", "HopHopQuest: configurações", "HopHopQuest: настройки", "HopHopQuest 设置", "HopHopQuest 設定"],
		[
			"Teil von HopHopQuest: das Einstellungsfenster, seine Darstellungsseiten und ihre Vorschauen. Wird geladen, wenn du die Einstellungen öffnest.",
			"Parte de HopHopQuest: la ventana de configuración, sus páginas de aspecto y sus vistas previas. Se carga al abrir la configuración.",
			"Parte de HopHopQuest: la ventana de configuración, sus páginas de aspecto y sus vistas previas. Se carga al abrir la configuración.",
			"Fait partie de HopHopQuest : la fenêtre des réglages, ses pages d'apparence et leurs aperçus. Chargé à l'ouverture des réglages.",
			"HopHopQuest의 일부: 설정 창과 모양 페이지, 그 미리 보기. 설정을 열 때 불러옵니다.",
			"Parte do HopHopQuest: a janela de configurações, suas páginas de aparência e as prévias delas. Carregado ao abrir as configurações.",
			"Часть HopHopQuest: окно настроек, его страницы оформления и их предпросмотр. Загружается при открытии настроек.",
			"HopHopQuest 的组成部分：设置窗口、外观页面及其预览。打开设置时加载。",
			"HopHopQuest 的一部分：設定視窗、外觀頁面及其預覽。開啟設定時載入。",
		],
	),
	// The quest-log modes (#3701): Free mode and the finished-quest guide's planner, loaded when one opens.
	(
		"HopHopQuest_FreeMode",
		["HopHopQuest-Freimodus", "HopHopQuest: modo libre", "HopHopQuest: modo libre", "HopHopQuest : mode libre", "HopHopQuest 자유 모드", "HopHopQuest: modo livre", "HopHopQuest: свободный режим", "HopHopQuest 自由模式", "HopHopQuest 自由模式"],
		[
			"Teil von HopHopQuest: der Freimodus, deine eigenen Quests als Guide, und der Guide zum Abgeben erledigter Quests. Wird geladen, wenn einer davon geöffnet wird.",
			"Parte de HopHopQuest: el modo libre, tus propias misiones como guía, y la guía para entregar tus misiones completadas. Se carga al abrir uno de ellos.",
			"Parte de HopHopQuest: el modo libre, tus propias misiones como guía, y la guía para entregar tus misiones terminadas. Se carga al abrir uno de ellos.",
			"Fait partie de HopHopQuest : le mode libre, vos propres quêtes comme guide, et le guide pour rendre vos quêtes terminées. Chargé à l'ouverture de l'un d'eux.",
			"HopHopQuest의 일부: 자유 모드(내가 받은 퀘스트를 가이드로)와 완료한 퀘스트 제출 가이드. 둘 중 하나를 열 때 불러옵니다.",
			"Parte do HopHopQuest: o modo livre, suas próprias missões como guia, e o guia para entregar suas missões concluídas. Carregado ao abrir um deles.",
			"Часть HopHopQuest: свободный режим, ваши собственные задания как гайд, и гайд для сдачи выполненных заданий. Загружается при открытии одного из них.",
			"HopHopQuest 的组成部分：自由模式（把你自己的任务当作指南）和交还已完成任务的指南。打开其中之一时加载。",
			"HopHopQuest 的一部分：自由模式（把你自己的任務當作指南）和繳交已完成任務的指南。開啟其中之一時載入。",
		],
	),
	// The session log (fork): a play session's routing reports in a saved file of its own, loaded when its switch is on.
	(
		"HopHopQuest_SessionLog",
		["HopHopQuest-Sitzungsprotokoll", "HopHopQuest: registro de sesión", "HopHopQuest: registro de sesión", "HopHopQuest : journal de session", "HopHopQuest 세션 기록", "HopHopQuest: registro de sessão", "HopHopQuest: журнал сеанса", "HopHopQuest 会话日志", "HopHopQuest 遊戲階段記錄"],
		[
			"Teil von HopHopQuest: speichert die Routenberichte einer Spielsitzung in einer eigenen Datei, ohne Charakternamen. Wird geladen, wenn sein Schalter an ist.",
			"Parte de HopHopQuest: guarda los informes de ruta de una sesión de juego en su propio archivo, sin nombres de personaje. Se carga cuando su interruptor está activado.",
			"Parte de HopHopQuest: guarda los informes de ruta de una sesión de juego en su propio archivo, sin nombres de personaje. Se carga cuando su interruptor está activado.",
			"Fait partie de HopHopQuest : garde les rapports d'itinéraire d'une session de jeu dans son propre fichier, sans nom de personnage. Chargé quand son interrupteur est activé.",
			"HopHopQuest의 일부: 플레이 세션의 경로 보고서를 캐릭터 이름 없이 자체 저장 파일에 보관합니다. 스위치를 켜면 불러옵니다.",
			"Parte do HopHopQuest: guarda os relatórios de rota de uma sessão de jogo em seu próprio arquivo, sem nomes de personagem. Carregado quando sua chave está ligada.",
			"Часть HopHopQuest: сохраняет отчёты о маршруте игрового сеанса в собственный файл, без имён персонажей. Загружается, когда его переключатель включён.",
			"HopHopQuest 的组成部分：把一次游戏会话的路线报告存入它自己的保存文件，不含角色名。开关打开时加载。",
			"HopHopQuest 的一部分：把一次遊戲階段的路線報告存入它自己的儲存檔，不含角色名稱。開關開啟時載入。",
		],
	),
	// The ground trail (#705): its painter and introduction, loaded when the trail is turned on or its introduction opens.
	(
		"HopHopQuest_GroundTrail",
		["HopHopQuest-Bodenspur", "HopHopQuest: rastro en el suelo", "HopHopQuest: rastro en el suelo", "HopHopQuest : traînée au sol", "HopHopQuest 지면 길잡이", "HopHopQuest: rastro no chão", "HopHopQuest: след на земле", "HopHopQuest 地面轨迹", "HopHopQuest 地面軌跡"],
		[
			"Teil von HopHopQuest: die Bodenspur, Funken vor dir entlang deiner Route. Wird geladen, wenn du sie einschaltest.",
			"Parte de HopHopQuest: el rastro en el suelo, destellos delante de ti a lo largo de tu ruta. Se carga al activarlo.",
			"Parte de HopHopQuest: el rastro en el suelo, destellos delante de ti a lo largo de tu ruta. Se carga al activarlo.",
			"Fait partie de HopHopQuest : la traînée au sol, des étincelles devant vous le long de votre itinéraire. Chargé quand vous l'activez.",
			"HopHopQuest의 일부: 지면 길잡이, 경로를 따라 앞쪽 바닥에 반짝임을 그립니다. 켤 때 불러옵니다.",
			"Parte do HopHopQuest: o rastro no chão, brilhos à sua frente ao longo da rota. Carregado ao ativá-lo.",
			"Часть HopHopQuest: след на земле, искры впереди вдоль вашего маршрута. Загружается, когда вы его включаете.",
			"HopHopQuest 的组成部分：地面轨迹，沿你的路线在前方地面上闪烁。开启时加载。",
			"HopHopQuest 的一部分：地面軌跡，沿你的路線在前方地面上閃爍。開啟時載入。",
		],
	),
	// The group finder: players on the same quests, loaded while it is on.
	(
		"HopHopQuest_GroupFinder",
		["HopHopQuest-Gruppensuche", "HopHopQuest: buscador de grupo", "HopHopQuest: buscador de grupo", "HopHopQuest : recherche de groupe", "HopHopQuest 파티 찾기", "HopHopQuest: localizador de grupo", "HopHopQuest: поиск группы", "HopHopQuest 队伍查找", "HopHopQuest 隊伍搜尋"],
		[
			"Teil von HopHopQuest: findet Spieler, die es nutzen und an deinen Quests sind, um mit ihnen eine Gruppe zu bilden. Wird geladen, solange es eingeschaltet ist.",
			"Parte de HopHopQuest: encuentra a los jugadores que lo usan y hacen tus misiones, para agruparte con ellos. Se carga mientras está activado.",
			"Parte de HopHopQuest: encuentra a los jugadores que lo usan y hacen tus misiones, para agruparte con ellos. Se carga mientras está activado.",
			"Fait partie de HopHopQuest : trouve les joueurs qui l'utilisent et font vos quêtes, pour grouper avec eux. Chargé tant qu'il est activé.",
			"HopHopQuest의 일부: 같은 퀘스트를 하는 HopHopQuest 사용자를 찾아 함께 파티를 맺습니다. 켜져 있는 동안 불러옵니다.",
			"Parte do HopHopQuest: encontra os jogadores que o usam e fazem suas missões, para formar grupo com eles. Carregado enquanto estiver ativado.",
			"Часть HopHopQuest: находит игроков с HopHopQuest на ваших заданиях, чтобы собраться с ними в группу. Загружается, пока включён.",
			"HopHopQuest 的组成部分：寻找正在做你的任务、同样使用它的玩家，与他们组队。开启时加载。",
			"HopHopQuest 的一部分：尋找正在做你的任務、同樣使用它的玩家，與他們組隊。開啟時載入。",
		],
	),
	// The Language setting's early copy (HopHopQuest_Language): loaded before HopHopQuest, so its files load in that language.
	(
		"HopHopQuest_Language",
		["HopHopQuest-Sprache", "HopHopQuest: idioma", "HopHopQuest: idioma", "HopHopQuest : langue", "HopHopQuest 언어", "HopHopQuest: idioma", "HopHopQuest: язык", "HopHopQuest 语言", "HopHopQuest 語言"],
		[
			"Teil von HopHopQuest: hält die in den Einstellungen gewählte Sprache bereit, schon während HopHopQuest lädt, damit ganz HopHopQuest in ihr erscheint.",
			"Parte de HopHopQuest: guarda el idioma elegido en la configuración para que HopHopQuest lo lea ya al cargarse y se muestre entero en él.",
			"Parte de HopHopQuest: guarda el idioma elegido en la configuración para que HopHopQuest lo lea ya al cargarse y se muestre entero en él.",
			"Fait partie de HopHopQuest : garde la langue choisie dans les réglages pour que HopHopQuest la lise dès son chargement et s'affiche entièrement dans cette langue.",
			"HopHopQuest의 일부: 설정에서 고른 언어를 보관해 HopHopQuest가 불러오는 순간부터 읽게 하여, HopHopQuest 전체가 그 언어로 표시됩니다.",
			"Parte do HopHopQuest: guarda o idioma escolhido nas configurações para que o HopHopQuest o leia já ao carregar e apareça todo nele.",
			"Часть HopHopQuest: хранит язык, выбранный в настройках, чтобы HopHopQuest читал его уже при загрузке и весь отображался на нём.",
			"HopHopQuest 的组成部分：保存在设置中选择的语言，让 HopHopQuest 加载时就能读取，使整个 HopHopQuest 都以该语言显示。",
			"HopHopQuest 的一部分：保存在設定中選擇的語言，讓 HopHopQuest 載入時就能讀取，使整個 HopHopQuest 都以該語言顯示。",
		],
	),
	// HopHopQuest's eleven skins and the Atlas layout (one folder since 0.4.3, #3507): loaded with the first one used or
	// listed.
	(
		"HopHopQuest_Skins",
		["HopHopQuest-Skins", "HopHopQuest: aspectos", "HopHopQuest: aspectos", "HopHopQuest : skins", "HopHopQuest 스킨", "HopHopQuest: aparências", "HopHopQuest: облики", "HopHopQuest 皮肤", "HopHopQuest 外觀主題"],
		[
			"Teil von HopHopQuest: seine elf Skins und das Atlas-Layout. Wird geladen, wenn du einen davon verwendest oder die Einstellungen sie auflisten.",
			"Parte de HopHopQuest: sus once aspectos y el diseño Atlas. Se carga al usar uno de ellos o cuando la configuración los muestra.",
			"Parte de HopHopQuest: sus once aspectos y el diseño Atlas. Se carga al usar uno de ellos o cuando la configuración los muestra.",
			"Fait partie de HopHopQuest : ses onze skins et la disposition Atlas. Chargé quand vous en utilisez un ou quand les réglages les affichent.",
			"HopHopQuest의 일부: 스킨 열한 가지와 Atlas 레이아웃. 그중 하나를 쓰거나 설정에서 목록을 보일 때 불러옵니다.",
			"Parte do HopHopQuest: suas onze aparências e o layout Atlas. Carregado ao usar uma delas ou quando as configurações as mostram.",
			"Часть HopHopQuest: его одиннадцать обликов и макет Atlas. Загружается, когда выбран один из них или когда настройки показывают их список.",
			"HopHopQuest 的组成部分：十一款皮肤和 Atlas 布局。使用其中之一或在设置中列出它们时加载。",
			"HopHopQuest 的一部分：十一款外觀主題與 Atlas 版面。使用其中之一或在設定中列出它們時載入。",
		],
	),
	(
		"HopHopQuest_QuestDB",
		["HopHopQuest Quest-Datenbank", "HopHopQuest: base de datos de misiones", "HopHopQuest: base de datos de misiones", "HopHopQuest : base de données des quêtes", "HopHopQuest 퀘스트 데이터베이스", "HopHopQuest: banco de dados de missões", "HopHopQuest: база заданий", "HopHopQuest 任务数据库", "HopHopQuest 任務資料庫"],
		[
			"Quest-, NPC-, Objekt- und Gegenstandsdaten für HopHopQuests Questmarkierungen und Tooltips. Wird bei Bedarf geladen.",
			"Datos de misiones, PNJ y objetos para los marcadores de misión y las descripciones emergentes de HopHopQuest. Se carga bajo demanda.",
			"Datos de misiones, PNJ y objetos para los marcadores de misión y las descripciones emergentes de HopHopQuest. Se carga bajo demanda.",
			"Données des quêtes, PNJ et objets pour les marqueurs de quête et les infobulles de HopHopQuest. Chargé à la demande.",
			"HopHopQuest 퀘스트 표시와 툴팁에 쓰는 퀘스트, NPC, 물체, 아이템 데이터. 필요할 때 불러옵니다.",
			"Dados de missões, PNJs, objetos e itens para os marcadores de missão e as dicas do HopHopQuest. Carregado sob demanda.",
			"Данные заданий, NPC, объектов и предметов для меток заданий и подсказок HopHopQuest. Загружается по требованию.",
			"HopHopQuest 任务标记和鼠标提示所用的任务、NPC、物体和物品数据。按需加载。",
			"HopHopQuest 任務標記與滑鼠提示所用的任務、NPC、物件與物品資料。按需載入。",
		],
	),
	(
		"HopHopQuest_Recorder",
		["HopHopQuest Recorder", "HopHopQuest Recorder", "HopHopQuest Recorder", "HopHopQuest : enregistreur", "HopHopQuest 기록기", "HopHopQuest: gravador", "HopHopQuest: запись", "HopHopQuest 记录器", "HopHopQuest 記錄器"],
		[
			"Zeichnet beim Spielen Quests, Wege und Weltdaten auf, um HopHopQuest-Guides zu schreiben. /psrec",
			"Graba misiones, rutas y datos del mundo mientras juegas, para crear guías de HopHopQuest. /psrec",
			"Graba misiones, rutas y datos del mundo mientras juegas, para crear guías de HopHopQuest. /psrec",
			"Enregistre les quêtes, les trajets et les données du monde pendant que vous jouez, pour écrire des guides HopHopQuest. /psrec",
			"플레이하는 동안 퀘스트, 경로, 월드 데이터를 기록해 HopHopQuest 가이드 작성에 씁니다. /psrec",
			"Grava missões, rotas e dados do mundo enquanto você joga, para criar guias do HopHopQuest. /psrec",
			"Записывает задания, маршруты и данные мира во время игры, для создания гайдов HopHopQuest. /psrec",
			"在游戏时记录任务、路线和世界数据，用于编写 HopHopQuest 指南。/psrec",
			"在遊戲時記錄任務、路線與世界資料，用於撰寫 HopHopQuest 指南。/psrec",
		],
	),
	// The games to play on a flight (Maps/Arcade.lua): loaded the first time Play is pressed.
	(
		"HopHopQuest_Arcade",
		["HopHopQuest Arcade", "HopHopQuest: arcade", "HopHopQuest: arcade", "HopHopQuest : arcade", "HopHopQuest 아케이드", "HopHopQuest: arcade", "HopHopQuest: аркада", "HopHopQuest 街机", "HopHopQuest 街機"],
		[
			"Teil von HopHopQuest: Spiele zum Spielen während eines Flugs. Wird geladen, wenn du auf Spielen klickst.",
			"Parte de HopHopQuest: juegos para jugar durante un vuelo. Se carga cuando pulsas Jugar.",
			"Parte de HopHopQuest: juegos para jugar durante un vuelo. Se carga cuando pulsas Jugar.",
			"Fait partie de HopHopQuest : des jeux à jouer pendant un vol. Chargé quand vous cliquez sur Jouer.",
			"HopHopQuest의 일부: 비행 중에 즐기는 게임. 플레이를 누르면 불러옵니다.",
			"Parte do HopHopQuest: jogos para jogar durante um voo. Carregado quando você clica em Jogar.",
			"Часть HopHopQuest: игры, чтобы поиграть в полёте. Загружается, когда вы нажимаете «Играть».",
			"HopHopQuest 的组成部分：飞行途中可玩的游戏。点击“开始游戏”时加载。",
			"HopHopQuest 的一部分：飛行途中可玩的遊戲。點擊「開始遊戲」時載入。",
		],
	),
	// HopHopQuest Diagnostics (a maintainer's addon): in the repository only, never in a release.
	(
		"HopHopQuest_Diagnostics",
		["HopHopQuest: Diagnose", "HopHopQuest: diagnóstico", "HopHopQuest: diagnóstico", "HopHopQuest : diagnostic", "HopHopQuest 진단", "HopHopQuest: diagnóstico", "HopHopQuest: диагностика", "HopHopQuest 诊断", "HopHopQuest 診斷"],
		[
			"Zeichnet während einer Spielsitzung Bildzeiten, CPU und Speicher jedes Addons, Garbage Collection und Spielereignisse auf, um die Ursache von Rucklern zu finden. /psdiag",
			"Registra durante una sesión de juego los tiempos de fotograma, la CPU y la memoria de cada addon, la recolección de basura y los eventos del juego, para encontrar la causa de los tirones. /psdiag",
			"Registra durante una sesión de juego los tiempos de fotograma, la CPU y la memoria de cada addon, la recolección de basura y los eventos del juego, para encontrar la causa de los tirones. /psdiag",
			"Enregistre pendant une session de jeu la durée des images, le processeur et la mémoire de chaque addon, le ramasse-miettes et les événements du jeu, pour trouver la cause des saccades. /psdiag",
			"플레이 세션 동안 프레임 시간, 애드온별 CPU와 메모리, 가비지 컬렉션, 게임 이벤트를 기록해 끊김의 원인을 찾습니다. /psdiag",
			"Grava durante uma sessão de jogo os tempos de quadro, a CPU e a memória de cada addon, a coleta de lixo e os eventos do jogo, para achar a causa dos travamentos. /psdiag",
			"Записывает за игровую сессию время кадров, процессор и память каждого аддона, сборку мусора и игровые события, чтобы найти причину подтормаживаний. /psdiag",
			"在一次游戏过程中记录帧时间、每个插件的 CPU 和内存、垃圾回收和游戏事件，用于找出卡顿的原因。/psdiag",
			"在一次遊戲過程中記錄影格時間、每個插件的 CPU 與記憶體、垃圾回收和遊戲事件，用於找出卡頓的原因。/psdiag",
		],
	),
	// The Skin API's example (docs/SKINS-API.md): in the repository only, never in a release.
	(
		"HopHopQuest_Skin_Example",
		["HopHopQuest: Design-Beispiel", "HopHopQuest: tema de ejemplo", "HopHopQuest: tema de ejemplo", "HopHopQuest : habillage d'exemple", "HopHopQuest 스킨 예제", "HopHopQuest: tema de exemplo", "HopHopQuest: пример оформления", "HopHopQuest 皮肤示例", "HopHopQuest 皮膚範例"],
		[
			"Ein Beispiel-Design für HopHopQuest (Moonlit) für Design-Autoren. Nicht Teil von HopHopQuests Veröffentlichung.",
			"Un tema de ejemplo para HopHopQuest (Moonlit), para autores de temas. No forma parte de la versión de HopHopQuest.",
			"Un tema de ejemplo para HopHopQuest (Moonlit), para autores de temas. No forma parte de la versión de HopHopQuest.",
			"Un habillage d'exemple pour HopHopQuest (Moonlit), pour les auteurs d'habillages. Ne fait pas partie de la version publiée de HopHopQuest.",
			"스킨 제작자를 위한 HopHopQuest 예제 스킨(Moonlit). HopHopQuest 배포판에는 포함되지 않습니다.",
			"Um tema de exemplo para o HopHopQuest (Moonlit), para autores de temas. Não faz parte da versão do HopHopQuest.",
			"Пример оформления для HopHopQuest (Moonlit) для авторов оформлений. Не входит в выпуск HopHopQuest.",
			"供皮肤作者参考的 HopHopQuest 示例皮肤（Moonlit）。不属于 HopHopQuest 的发行版。",
			"供皮膚作者參考的 HopHopQuest 範例皮膚（Moonlit）。不屬於 HopHopQuest 的發行版本。",
		],
	),
	(
		"HopHopQuest_trTR",
		["HopHopQuest - Türkisch", "HopHopQuest - turco", "HopHopQuest - turco", "HopHopQuest - turc", "HopHopQuest - 터키어", "HopHopQuest - turco", "HopHopQuest - турецкий", "HopHopQuest - 土耳其语", "HopHopQuest - 土耳其語"],
		[
			"Oberfläche und Guide-Texte für HopHopQuest. Sprache: Türkisch. Es gibt keinen türkischen Client: wird mit HopHopQuests Spracheinstellung gewählt, die Spielnamen bleiben die des Clients.",
			"Interfaz y textos de las guías de HopHopQuest. Idioma: turco. No hay cliente en turco: se elige con el ajuste de idioma de HopHopQuest y los nombres del juego siguen los del cliente.",
			"Interfaz y textos de las guías de HopHopQuest. Idioma: turco. No hay cliente en turco: se elige con el ajuste de idioma de HopHopQuest y los nombres del juego siguen los del cliente.",
			"Interface et textes des guides de HopHopQuest. Langue : turc. Il n'y a pas de client turc : se choisit avec le réglage de langue de HopHopQuest, les noms du jeu restent ceux du client.",
			"HopHopQuest 인터페이스와 가이드 텍스트. 언어: 터키어. 터키어 클라이언트가 없으므로 HopHopQuest의 언어 설정에서 선택하며, 게임 이름은 클라이언트의 이름을 따릅니다.",
			"Interface e textos dos guias do HopHopQuest. Idioma: turco. Não há cliente em turco: escolhido na configuração de idioma do HopHopQuest; os nomes do jogo continuam os do cliente.",
			"Интерфейс и тексты гайдов HopHopQuest. Язык: турецкий. Турецкого клиента нет: выбирается в настройке языка HopHopQuest, названия из игры остаются как в клиенте.",
			"HopHopQuest 的界面和指南文本。语言：土耳其语。没有土耳其语客户端：在 HopHopQuest 的语言设置中选择，游戏名称保持客户端的名称。",
			"HopHopQuest 的介面與指南文字。語言：土耳其語。沒有土耳其語用戶端：在 HopHopQuest 的語言設定中選擇，遊戲名稱保持用戶端的名稱。",
		],
	),
];

/// The per-language folders: (prefix, [(title, notes)] in CLIENT_LOCALE_CODES order), %1 the locale code, %2 the
/// folder's language in this language. HopHopQuest_<locale> holds our guides' texts and the game's names in
/// that language (`language_addon`).
static PER_LANGUAGE: &[(&str, [(&str, &str); 9])] = &[(
	LANGUAGE_PREFIX,
	[
		(
			"HopHopQuest - %2",
			"Guide-Texte und Spielnamen für HopHopQuest (Quests, NPCs, Objekte, Gegenstände, Instanzen und mehr). Sprache: %2. Wird bei Bedarf geladen, nur in einem Client dieser Sprache.",
		),
		(
			"HopHopQuest - %2",
			"Textos de las guías y nombres del juego para HopHopQuest (misiones, PNJ, objetos, instancias y más). Idioma: %2. Se carga bajo demanda solo en un cliente en ese idioma.",
		),
		(
			"HopHopQuest - %2",
			"Textos de las guías y nombres del juego para HopHopQuest (misiones, PNJ, objetos, instancias y más). Idioma: %2. Se carga bajo demanda solo en un cliente en ese idioma.",
		),
		(
			"HopHopQuest - %2",
			"Textes des guides et noms du jeu pour HopHopQuest (quêtes, PNJ, objets, instances et plus). Langue : %2. Chargé à la demande, uniquement sur un client dans cette langue.",
		),
		("HopHopQuest - %2", "HopHopQuest 가이드 텍스트와 게임 이름(퀘스트, NPC, 물체, 아이템, 인스턴스 등). 언어: %2. 해당 언어 클라이언트에서만 필요할 때 불러옵니다."),
		(
			"HopHopQuest - %2",
			"Textos dos guias e nomes do jogo para o HopHopQuest (missões, PNJs, objetos, itens, instâncias e mais). Idioma: %2. Carregado sob demanda, só em um cliente nesse idioma.",
		),
		(
			"HopHopQuest - %2",
			"Тексты гайдов и названия из игры для HopHopQuest (задания, NPC, объекты, предметы, подземелья и другое). Язык: %2. Загружается по требованию, только в клиенте на этом языке.",
		),
		("HopHopQuest - %2", "HopHopQuest 的指南文本和游戏名称（任务、NPC、物体、物品、副本等）。语言：%2。仅在该语言的客户端中按需加载。"),
		("HopHopQuest - %2", "HopHopQuest 的指南文字與遊戲名稱（任務、NPC、物件、物品、副本等）。語言：%2。僅在該語言的用戶端中按需載入。"),
	],
)];

/// What a language folder's name starts with: HopHopQuest_<locale>.
pub const LANGUAGE_PREFIX: &str = "HopHopQuest_";

/// The language folder of `locale` (docs/ARCHITECTURE.md, "Localisation", "Names" and "Guide texts"):
/// HopHopQuest's interface strings (Interface.lua, `forge i18n sync`), our guides' texts (Texts.lua,
/// `forge guide compile`) and the game's names (Names.lua, `forge data names`) in that language, in one
/// load-on-demand addon that Core/Locale.lua loads on a client in that language.
pub fn language_addon(locale: &str) -> String {
	format!("{LANGUAGE_PREFIX}{locale}")
}

/// The folders the language folders replaced (0.3.0): HopHopQuest_Guides_<locale> and
/// HopHopQuest_Names_<locale>. HopHopQuest never loads them, and a release never ships them.
pub fn retired_language_addons(locale: &str) -> [String; 2] {
	[format!("HopHopQuest_Guides_{locale}"), format!("HopHopQuest_Names_{locale}")]
}

/// The language folder's interface strings (`forge i18n sync` and the translators): never written or
/// removed by `forge guide compile`, `forge data names` or `forge data subzones`.
pub const INTERFACE_FILE: &str = "Interface.lua";

/// The language folder's files, in load order: every writer of the folder lists all four.
pub const LANGUAGE_FILES: [&str; 4] = [INTERFACE_FILE, "Names.lua", "Subzones.lua", "Texts.lua"];

/// <HopHopQuest_<locale>>.toc, written whole and alike by `forge guide compile` (Texts.lua), `forge data
/// names` (Names.lua) and `forge data subzones` (Subzones.lua), so any may run first. `version`: the
/// release's. A language with no game client (trTR) has no names or subzones: its folder holds the
/// interface strings and the guide texts, and the Language setting loads it.
pub fn language_toc(locale: &str, iface: &str, version: &str) -> String {
	let language = crate::locales::language(locale);
	let client = crate::locales::locale(locale).is_some_and(|l| l.client);
	let name = language_addon(locale);
	let mut lines = vec![format!("## Interface: {iface}"), format!("## Title: HopHopQuest - {language}")];
	lines.push(if client {
		format!("## Notes: Guide texts and the game's names (quests, NPCs, objects, items, instances and more) in {language} for HopHopQuest. Loaded on demand on a {language} client.")
	} else {
		format!(
			"## Notes: Interface and guide texts in {language} for HopHopQuest. There is no {language} game client: chosen with HopHopQuest's Language setting, the game's names stay the client's."
		)
	});
	lines.extend(toc_lines(&name));
	lines.extend([
		"## Author: HopHopQuest".to_string(),
		format!("## Version: {version}"),
		"## Category: HopHopQuest".into(),
		"## Group: HopHopQuest".into(),
		"## LoadOnDemand: 1".into(),
		"## Dependencies: HopHopQuest".into(),
		"## X-HopHopQuest-Texts: guides".into(),
		format!("## X-HopHopQuest-Locale: {locale}"),
		"## X-License: GPL-3.0-only".into(),
		if client {
			format!("# {} (Texts.lua), `forge data names` (Names.lua) and `forge data subzones` (Subzones.lua). Do not edit: rebuild with those commands.", crate::format::GENERATED_MARKER)
		} else {
			format!("# {} (Texts.lua). Do not edit: rebuild with that command.", crate::format::GENERATED_MARKER)
		},
		String::new(),
	]);
	if client {
		lines.extend(LANGUAGE_FILES.map(String::from));
	} else {
		lines.extend([INTERFACE_FILE.to_string(), "Texts.lua".to_string()]);
	}
	format!("{}\n", lines.join("\n"))
}

/// Each language's name in each language: LANGUAGE_NAMES[in][of], both in CLIENT_LOCALE_CODES order.
static LANGUAGE_NAMES: [[&str; 9]; 9] = [
	["Deutsch", "Spanisch (Spanien)", "Spanisch (Lateinamerika)", "Französisch", "Koreanisch", "Portugiesisch (Brasilien)", "Russisch", "Chinesisch (vereinfacht)", "Chinesisch (traditionell)"],
	["alemán", "español (España)", "español (Latinoamérica)", "francés", "coreano", "portugués (Brasil)", "ruso", "chino (simplificado)", "chino (tradicional)"],
	["alemán", "español (España)", "español (Latinoamérica)", "francés", "coreano", "portugués (Brasil)", "ruso", "chino (simplificado)", "chino (tradicional)"],
	["allemand", "espagnol (Espagne)", "espagnol (Amérique latine)", "français", "coréen", "portugais (Brésil)", "russe", "chinois (simplifié)", "chinois (traditionnel)"],
	["독일어", "스페인어(스페인)", "스페인어(중남미)", "프랑스어", "한국어", "포르투갈어(브라질)", "러시아어", "중국어(간체)", "중국어(번체)"],
	["alemão", "espanhol (Espanha)", "espanhol (América Latina)", "francês", "coreano", "português (Brasil)", "russo", "chinês (simplificado)", "chinês (tradicional)"],
	["немецкий", "испанский (Испания)", "испанский (Латинская Америка)", "французский", "корейский", "португальский (Бразилия)", "русский", "китайский (упрощенный)", "китайский (традиционный)"],
	["德语", "西班牙语（西班牙）", "西班牙语（拉丁美洲）", "法语", "韩语", "葡萄牙语（巴西）", "俄语", "简体中文", "繁体中文"],
	["德語", "西班牙語（西班牙）", "西班牙語（拉丁美洲）", "法語", "韓語", "葡萄牙語（巴西）", "俄語", "簡體中文", "繁體中文"],
];

/// TOC_ADDONS: the addons with fixed texts, in order.
pub fn toc_addons() -> Vec<&'static str> {
	TEXT.iter().map(|t| t.0).collect()
}

/// addon -> [(locale, title, notes)] in CLIENT_LOCALE_CODES order.
pub fn toc_text(addon: &str) -> Result<Vec<(&'static str, String, String)>, String> {
	if let Some((_, titles, notes)) = TEXT.iter().find(|t| t.0 == addon) {
		return Ok(CLIENT_LOCALE_CODES.iter().enumerate().map(|(i, l)| (*l, titles[i].to_string(), notes[i].to_string())).collect());
	}
	for (prefix, templates) in PER_LANGUAGE {
		let Some(pack) = addon.strip_prefix(prefix) else { continue };
		let Some(pi) = CLIENT_LOCALE_CODES.iter().position(|l| *l == pack) else { break };
		let fill = |s: &str, li: usize| s.replacen("%1", pack, 1).replacen("%2", LANGUAGE_NAMES[li][pi], 1);
		return Ok(CLIENT_LOCALE_CODES.iter().enumerate().map(|(i, l)| (*l, fill(templates[i].0, i), fill(templates[i].1, i))).collect());
	}
	Err(format!("no AddOns-list translations for {addon} (tools/lib/i18n/toc.js)"))
}

/// Panics (as the JS throws) for an addon without translations.
pub fn toc_lines(addon: &str) -> Vec<String> {
	let text = toc_text(addon).unwrap_or_else(|e| panic!("{e}"));
	let mut out = Vec::new();
	for (l, title, notes) in text {
		out.push(format!("## Title-{l}: {title}"));
		out.push(format!("## Notes-{l}: {notes}"));
	}
	out
}
