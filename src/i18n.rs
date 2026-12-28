//! Traduzioni. La chiave e' il testo italiano scritto nel codice; `draw_text` e `measure_text`
//! traducono da soli i testi fissi, per quelli con numeri o nomi si usa `trf`.
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const LANGUAGES: [&str; 6] = ["Italiano", "English", "Español", "Português", "Русский", "中文"];
static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set_language(i: usize) { CURRENT.store(i % LANGUAGES.len(), Ordering::Relaxed); }

/// Testo nella lingua scelta; se non c'e' traduzione resta com'e' (nomi, numeri...).
pub fn tr(text: &str) -> Cow<'_, str> {
    let lang = CURRENT.load(Ordering::Relaxed);
    if lang == 0 { return Cow::Borrowed(text); }
    if let Some(row) = INDEX.get(text) { return Cow::Borrowed(row[lang - 1]); }
    // nomi di mappa: "Anello (surf)", "Ponte Rotto (vuoto)"
    for (suffix, row) in SUFFIXES {
        if let Some(name) = text.strip_suffix(suffix) { return Cow::Owned(format!("{name}{}", row[lang - 1])); }
    }
    Cow::Borrowed(text)
}

/// Traduce un modello con `{}` e li riempie in ordine.
pub fn trf(template: &str, args: &[&str]) -> String {
    let translated = tr(template);
    let mut parts = translated.split("{}");
    let mut out = parts.next().unwrap_or_default().to_string();
    for (i, part) in parts.enumerate() {
        out += args.get(i).copied().unwrap_or_default();
        out += part;
    }
    out
}

const SUFFIXES: [(&str, [&str; 5]); 3] = [
    (" (surf)", [" (surf)", " (surf)", " (surf)", " (сёрф)", "（滑坡）"]),
    (" (vuoto)", [" (void)", " (vacío)", " (vazio)", " (пустота)", "（虚空）"]),
    (" (competitiva)", [" (competitive)", " (competitivo)", " (competitivo)", " (турнир)", "（竞技）"]),
];

static INDEX: LazyLock<HashMap<&str, [&str; 5]>> = LazyLock::new(|| TABLE.iter().map(|r| (r[0], [r[1], r[2], r[3], r[4], r[5]])).collect());

/// italiano, inglese, spagnolo, portoghese, russo, cinese
pub const TABLE: &[[&str; 6]] = &[
    ["Pratica", "Practice", "Práctica", "Treino", "Тренировка", "练习"],
    ["Singleplayer", "Singleplayer", "Un jugador", "Um jogador", "Одиночная игра", "单人游戏"],
    ["Multiplayer", "Multiplayer", "Multijugador", "Multijogador", "Сетевая игра", "多人游戏"],
    ["Deathmatch FFA", "Deathmatch FFA", "Todos contra todos", "Todos contra todos", "Бой насмерть", "个人死斗"],
    ["Handicap Roulette", "Handicap Roulette", "Ruleta de hándicaps", "Roleta de desvantagens", "Рулетка помех", "减益轮盘"],
    ["Corsa alle armi", "Gun Race", "Carrera de armas", "Corrida armada", "Гонка вооружений", "军备竞赛"],
    ["CQB", "CQB", "CQB", "CQB", "Ближний бой", "近距离作战"],
    ["Indietro", "Back", "Atrás", "Voltar", "Назад", "返回"],
    ["Ospita partita", "Host game", "Crear partida", "Criar partida", "Создать игру", "创建房间"],
    ["Entra con codice", "Join with code", "Entrar con código", "Entrar com código", "Войти по коду", "输入代码加入"],
    ["CODICE STANZA", "ROOM CODE", "CÓDIGO DE SALA", "CÓDIGO DA SALA", "КОД КОМНАТЫ", "房间代码"],
    ["IMPOSTAZIONI", "SETTINGS", "AJUSTES", "CONFIGURAÇÕES", "НАСТРОЙКИ", "设置"],
    ["ESCI DAL GIOCO", "QUIT GAME", "SALIR DEL JUEGO", "SAIR DO JOGO", "ВЫЙТИ ИЗ ИГРЫ", "退出游戏"],
    ["MENU PRINCIPALE", "MAIN MENU", "MENÚ PRINCIPAL", "MENU PRINCIPAL", "ГЛАВНОЕ МЕНЮ", "主菜单"],
    ["ARENA COMBAT  /  ONLINE & OFFLINE", "ARENA COMBAT  /  ONLINE & OFFLINE", "COMBATE EN ARENA  /  EN LÍNEA Y LOCAL", "COMBATE DE ARENA  /  ONLINE E OFFLINE", "АРЕНА  /  ПО СЕТИ И БЕЗ", "竞技场对战  /  联机与单机"],
    ["OPERATORE", "OPERATOR", "OPERADOR", "OPERADOR", "БОЕЦ", "特工"],
    ["Configura stanza", "Set up room", "Configurar sala", "Configurar sala", "Настройка комнаты", "房间设置"],
    ["Scegli la mappa", "Choose a map", "Elige el mapa", "Escolha o mapa", "Выбор карты", "选择地图"],
    ["Categorie", "Categories", "Categorías", "Categorias", "Категории", "分类"],
    ["Arena", "Arena", "Arena", "Arena", "Арена", "竞技场"],
    ["Competitiva", "Competitive", "Competitivo", "Competitivo", "Турнирные", "竞技"],
    ["Surf", "Surf", "Surf", "Surf", "Сёрф", "滑坡"],
    ["Sandbox", "Sandbox", "Sandbox", "Sandbox", "Песочница", "沙盒"],
    ["ARENA", "ARENA", "ARENA", "ARENA", "АРЕНА", "竞技场"],
    ["Bot: {}", "Bots: {}", "Bots: {}", "Bots: {}", "Боты: {}", "机器人: {}"],
    ["Difficoltà: {}", "Difficulty: {}", "Dificultad: {}", "Dificuldade: {}", "Сложность: {}", "难度: {}"],
    ["Kill: {}", "Kills: {}", "Bajas: {}", "Abates: {}", "Фраги: {}", "击杀: {}"],
    ["Tempo: {}", "Time: {}", "Tiempo: {}", "Tempo: {}", "Время: {}", "时间: {}"],
    ["{} min", "{} min", "{} min", "{} min", "{} мин", "{} 分钟"],
    ["no", "off", "no", "não", "нет", "无"],
    ["Semplice", "Very easy", "Muy fácil", "Muito fácil", "Новичок", "入门"],
    ["Facile", "Easy", "Fácil", "Fácil", "Лёгкий", "简单"],
    ["Normale", "Normal", "Normal", "Normal", "Нормальный", "普通"],
    ["Difficile", "Hard", "Difícil", "Difícil", "Сложный", "困难"],
    ["Impossibile", "Impossible", "Imposible", "Impossível", "Невозможный", "地狱"],
    ["ELIMINATO {}", "ELIMINATED {}", "ELIMINASTE A {}", "ELIMINOU {}", "УБИТ: {}", "击杀 {}"],
    ["SLOT {} / 3", "SLOT {} / 3", "RANURA {} / 3", "ESPAÇO {} / 3", "СЛОТ {} / 3", "栏位 {} / 3"],
    ["AMMO", "AMMO", "MUNICIÓN", "MUNIÇÃO", "ПАТРОНЫ", "弹药"],
    ["FRAG  {}", "FRAGS  {}", "BAJAS  {}", "ABATES  {}", "ФРАГИ  {}", "击杀  {}"],
    ["GIOCATORE", "PLAYER", "JUGADOR", "JOGADOR", "ИГРОК", "玩家"],
    ["PING", "PING", "PING", "PING", "ПИНГ", "延迟"],
    ["Cerco la partita...", "Looking for the match...", "Buscando la partida...", "Procurando a partida...", "Поиск игры...", "正在寻找对局..."],
    ["Connessione persa con chi ospita", "Lost connection to the host", "Se perdió la conexión con el anfitrión", "Conexão com o anfitrião perdida", "Связь с хостом потеряна", "与房主的连接已断开"],
    ["Controlla codice, firewall di chi ospita e versione.", "Check the code, the host's firewall and the version.", "Revisa el código, el firewall del anfitrión y la versión.", "Verifique o código, o firewall do anfitrião e a versão.", "Проверьте код, брандмауэр хоста и версию.", "请检查代码、房主的防火墙和游戏版本。"],
    ["Nessuno", "None", "Ninguno", "Nenhuma", "Нет", "无"],
    ["Senza salto", "No jumping", "Sin salto", "Sem pulo", "Без прыжков", "禁止跳跃"],
    ["Movimento lento", "Slow movement", "Movimiento lento", "Movimento lento", "Медленное движение", "移动缓慢"],
    ["Strafe invertito", "Inverted strafe", "Lateral invertido", "Passo lateral invertido", "Инверсия стрейфа", "左右反向"],
    ["Comandi invertiti", "Inverted controls", "Controles invertidos", "Controles invertidos", "Инверсия управления", "控制反向"],
    ["Scatto", "Sprint", "Carrera", "Corrida", "Рывок", "疾跑"],
    ["Salto lunare", "Moon jump", "Salto lunar", "Pulo lunar", "Лунный прыжок", "月球跳跃"],
    ["Gravità pesante", "Heavy gravity", "Gravedad alta", "Gravidade pesada", "Сильная гравитация", "超重力"],
    ["Gravità leggera", "Light gravity", "Gravedad baja", "Gravidade leve", "Слабая гравитация", "低重力"],
    ["Fuoco rallentato", "Slow fire", "Disparo lento", "Disparo lento", "Медленная стрельба", "射速减慢"],
    ["{} · {} secondi", "{} · {} seconds", "{} · {} segundos", "{} · {} segundos", "{} · {} секунд", "{} · {} 秒"],
    ["HANDICAP  {}  ·  {}s", "HANDICAP  {}  ·  {}s", "HÁNDICAP  {}  ·  {}s", "DESVANTAGEM  {}  ·  {}s", "ПОМЕХА  {}  ·  {}с", "减益  {}  ·  {}秒"],
    ["VITTORIA!", "VICTORY!", "¡VICTORIA!", "VITÓRIA!", "ПОБЕДА!", "胜利！"],
    ["SCONFITTA", "DEFEAT", "DERROTA", "DERROTA", "ПОРАЖЕНИЕ", "失败"],
    ["PROTETTO (finché non ti muovi)", "PROTECTED (until you move)", "PROTEGIDO (hasta que te muevas)", "PROTEGIDO (até você se mover)", "ЗАЩИТА (пока не двигаетесь)", "无敌保护（移动前有效）"],
    ["CODICE STANZA: {}", "ROOM CODE: {}", "CÓDIGO DE SALA: {}", "CÓDIGO DA SALA: {}", "КОД КОМНАТЫ: {}", "房间代码: {}"],
    ["ARSENALE", "ARSENAL", "ARSENAL", "ARSENAL", "АРСЕНАЛ", "军械库"],
    ["Trascina le armi negli slot · massimo 3 equipaggiate", "Drag weapons into the slots · up to 3 equipped", "Arrastra las armas a las ranuras · máximo 3", "Arraste as armas para os espaços · máximo 3", "Перетащите оружие в слоты · не более 3", "将武器拖到栏位 · 最多装备 3 件"],
    ["TRASCINA QUI UN'ARMA", "DRAG A WEAPON HERE", "ARRASTRA AQUÍ UN ARMA", "ARRASTE UMA ARMA AQUI", "ПЕРЕТАЩИТЕ ОРУЖИЕ", "将武器拖到此处"],
    ["TUTTE LE ARMI", "ALL WEAPONS", "TODAS LAS ARMAS", "TODAS AS ARMAS", "ВСЁ ОРУЖИЕ", "全部武器"],
    ["EQUIPAGGIATA", "EQUIPPED", "EQUIPADA", "EQUIPADA", "ВЫБРАНО", "已装备"],
    ["TRASCINA IN UNO SLOT", "DRAG TO A SLOT", "ARRASTRA A UNA RANURA", "ARRASTE PARA UM ESPAÇO", "ПЕРЕТАЩИТЕ В СЛОТ", "拖到栏位"],
    ["RILASCIA SU UNO SLOT", "DROP ON A SLOT", "SUELTA EN UNA RANURA", "SOLTE EM UM ESPAÇO", "ОТПУСТИТЕ НА СЛОТЕ", "在栏位上松开"],
    ["TASTO", "KEY", "TECLA", "TECLA", "КЛАВИША", "按键"],
    ["{} / 3 SLOT · 1 / 2 / 3 CAMBIA ARMA · B APRE L'ARSENALE", "{} / 3 SLOTS · 1 / 2 / 3 SWITCH WEAPON · B OPENS THE ARSENAL", "{} / 3 RANURAS · 1 / 2 / 3 CAMBIAR ARMA · B ABRE EL ARSENAL", "{} / 3 ESPAÇOS · 1 / 2 / 3 TROCAR ARMA · B ABRE O ARSENAL", "СЛОТЫ {} / 3 · 1 / 2 / 3 СМЕНА ОРУЖИЯ · B — АРСЕНАЛ", "栏位 {} / 3 · 1 / 2 / 3 切换武器 · B 打开军械库"],
    ["CONFERMA E TORNA AL GIOCO", "CONFIRM AND RETURN TO GAME", "CONFIRMAR Y VOLVER AL JUEGO", "CONFIRMAR E VOLTAR AO JOGO", "ПОДТВЕРДИТЬ И ВЕРНУТЬСЯ", "确认并返回游戏"],
    ["MISCHIA", "MELEE", "CUERPO A CUERPO", "CORPO A CORPO", "БЛИЖНИЙ", "近战"],
    ["CORTA", "SHORT", "CORTA", "CURTA", "МАЛАЯ", "近距离"],
    ["MEDIA", "MEDIUM", "MEDIA", "MÉDIA", "СРЕДНЯЯ", "中距离"],
    ["LUNGA", "LONG", "LARGA", "LONGA", "ДАЛЬНЯЯ", "远距离"],
    ["DANNO", "DAMAGE", "DAÑO", "DANO", "УРОН", "伤害"],
    ["CADENZA", "FIRE RATE", "CADENCIA", "CADÊNCIA", "ТЕМП", "射速"],
    ["PORTATA", "RANGE", "ALCANCE", "ALCANCE", "ДАЛЬНОСТЬ", "射程"],
    ["Piccozza", "Ice pick", "Piolet", "Picareta", "Ледоруб", "冰镐"],
    ["Schioppo", "Shotgun", "Escopeta", "Escopeta", "Дробовик", "霰弹枪"],
    ["Doppia canna", "Double barrel", "Doble cañón", "Cano duplo", "Двустволка", "双管猎枪"],
    ["Sparachiodi", "Nailgun", "Lanzaclavos", "Pistola de pregos", "Гвоздомёт", "钉枪"],
    ["Perforatore", "Perforator", "Perforador", "Perfurador", "Перфоратор", "穿透枪"],
    ["Lanciagranate", "Grenade launcher", "Lanzagranadas", "Lança-granadas", "Гранатомёт", "榴弹发射器"],
    ["Lanciarazzi", "Rocket launcher", "Lanzacohetes", "Lança-foguetes", "Ракетница", "火箭筒"],
    ["Folgoratore", "Lightning gun", "Cañón de rayos", "Canhão de raios", "Молниемёт", "闪电枪"],
    ["Fucile di precisione", "Sniper rifle", "Rifle de precisión", "Rifle de precisão", "Снайперская винтовка", "狙击步枪"],
    ["Carabina M4 CQB", "M4 CQB carbine", "Carabina M4 CQB", "Carabina M4 CQB", "Карабин M4", "M4 卡宾枪"],
    ["LOBBY", "LOBBY", "SALA DE ESPERA", "SALA DE ESPERA", "ЛОББИ", "房间大厅"],
    ["Codice stanza: {}", "Room code: {}", "Código de sala: {}", "Código da sala: {}", "Код комнаты: {}", "房间代码: {}"],
    ["Copia codice", "Copy code", "Copiar código", "Copiar código", "Копировать код", "复制代码"],
    ["Giocatori: {}", "Players: {}", "Jugadores: {}", "Jogadores: {}", "Игроков: {}", "玩家: {}"],
    ["Mappa: {}  >", "Map: {}  >", "Mapa: {}  >", "Mapa: {}  >", "Карта: {}  >", "地图: {}  >"],
    ["AVVIA PARTITA", "START MATCH", "INICIAR PARTIDA", "INICIAR PARTIDA", "НАЧАТЬ ИГРУ", "开始游戏"],
    ["In attesa che l'host avvii la partita...", "Waiting for the host to start...", "Esperando a que el anfitrión inicie...", "Aguardando o anfitrião iniciar...", "Ждём, когда хост начнёт игру...", "等待房主开始游戏..."],
    ["Impostazioni", "Settings", "Ajustes", "Configurações", "Настройки", "设置"],
    ["Esci dalla lobby", "Leave lobby", "Salir de la sala", "Sair da sala", "Покинуть лобби", "离开房间"],
    ["VOTO REGISTRATO", "VOTE SAVED", "VOTO REGISTRADO", "VOTO REGISTRADO", "ГОЛОС ПРИНЯТ", "投票已记录"],
    ["In attesa degli altri giocatori...", "Waiting for the other players...", "Esperando a los demás jugadores...", "Aguardando os outros jogadores...", "Ждём остальных игроков...", "等待其他玩家..."],
    ["PAUSA", "PAUSED", "PAUSA", "PAUSA", "ПАУЗА", "暂停"],
    ["Gioca / Riprendi", "Play / Resume", "Jugar / Continuar", "Jogar / Continuar", "Играть / Продолжить", "开始 / 继续"],
    ["Arsenale", "Arsenal", "Arsenal", "Arsenal", "Арсенал", "军械库"],
    ["Vota mappa", "Vote map", "Votar mapa", "Votar mapa", "Голосовать за карту", "投票选图"],
    ["Copia codice stanza", "Copy room code", "Copiar código de sala", "Copiar código da sala", "Копировать код комнаты", "复制房间代码"],
    ["Menu principale", "Main menu", "Menú principal", "Menu principal", "Главное меню", "主菜单"],
    ["Esci dal gioco", "Quit game", "Salir del juego", "Sair do jogo", "Выйти из игры", "退出游戏"],
    ["CHAT  {}_", "CHAT  {}_", "CHAT  {}_", "CHAT  {}_", "ЧАТ  {}_", "聊天  {}_"],
    ["Avanti", "Forward", "Adelante", "Frente", "Вперёд", "前进"],
    ["Sinistra", "Left", "Izquierda", "Esquerda", "Влево", "左移"],
    ["Destra", "Right", "Derecha", "Direita", "Вправо", "右移"],
    ["Salto", "Jump", "Saltar", "Pular", "Прыжок", "跳跃"],
    ["Ultima arma", "Last weapon", "Última arma", "Última arma", "Прошлое оружие", "上一件武器"],
    ["bianco", "white", "blanco", "branco", "белый", "白色"],
    ["verde", "green", "verde", "verde", "зелёный", "绿色"],
    ["rosso", "red", "rojo", "vermelho", "красный", "红色"],
    ["giallo", "yellow", "amarillo", "amarelo", "жёлтый", "黄色"],
    ["azzurro", "light blue", "celeste", "azul-claro", "голубой", "天蓝色"],
    ["croce", "cross", "cruz", "cruz", "крест", "十字"],
    ["punto", "dot", "punto", "ponto", "точка", "圆点"],
    ["cerchio", "circle", "círculo", "círculo", "круг", "圆圈"],
    ["croce + punto", "cross + dot", "cruz + punto", "cruz + ponto", "крест + точка", "十字 + 圆点"],
    ["nessuno", "none", "ninguno", "nenhuma", "нет", "无"],
    ["cerchio + punto", "circle + dot", "círculo + punto", "círculo + ponto", "круг + точка", "圆圈 + 圆点"],
    ["Gioco", "Game", "Juego", "Jogo", "Игра", "游戏"],
    ["Video", "Video", "Vídeo", "Vídeo", "Видео", "画面"],
    ["Audio", "Audio", "Audio", "Áudio", "Звук", "声音"],
    ["Tasti", "Keys", "Teclas", "Teclas", "Клавиши", "按键"],
    ["Mira", "Aim", "Apuntado", "Mira", "Прицел", "瞄准"],
    ["Mirino", "Crosshair", "Retícula", "Retículo", "Метка", "准星"],
    ["Pad", "Pad", "Mando", "Controle", "Геймпад", "手柄"],
    ["Stats", "Stats", "Datos", "Dados", "Счёт", "统计"],
    ["sì", "on", "sí", "sim", "да", "开"],
    ["Sensibilità: {}", "Sensitivity: {}", "Sensibilidad: {}", "Sensibilidade: {}", "Чувствительность: {}", "灵敏度: {}"],
    ["Autohop: {}", "Autohop: {}", "Salto automático: {}", "Pulo automático: {}", "Автопрыжок: {}", "自动连跳: {}"],
    ["Mostra velocità: {}", "Show speed: {}", "Mostrar velocidad: {}", "Mostrar velocidade: {}", "Показывать скорость: {}", "显示速度: {}"],
    ["Mira assistita mouse: {}", "Mouse aim assist: {}", "Ayuda de puntería (ratón): {}", "Assistência de mira (mouse): {}", "Помощь прицела (мышь): {}", "鼠标辅助瞄准: {}"],
    ["Nome giocatore: {}", "Player name: {}", "Nombre: {}", "Nome: {}", "Имя игрока: {}", "玩家名称: {}"],
    ["Lingua: {}", "Language: {}", "Idioma: {}", "Idioma: {}", "Язык: {}", "语言: {}"],
    ["Campo visivo: {}", "Field of view: {}", "Campo de visión: {}", "Campo de visão: {}", "Угол обзора: {}", "视野: {}"],
    ["Schermo intero: {}", "Fullscreen: {}", "Pantalla completa: {}", "Tela cheia: {}", "Полный экран: {}", "全屏: {}"],
    ["illimitati", "unlimited", "sin límite", "ilimitado", "без ограничения", "无限制"],
    ["Limite FPS: {}", "FPS limit: {}", "Límite de FPS: {}", "Limite de FPS: {}", "Лимит FPS: {}", "帧数上限: {}"],
    ["Volume generale", "Master volume", "Volumen general", "Volume geral", "Общая громкость", "总音量"],
    ["Armi", "Weapons", "Armas", "Armas", "Оружие", "武器"],
    ["Passi, salti, esplosioni", "Steps, jumps, explosions", "Pasos, saltos, explosiones", "Passos, pulos, explosões", "Шаги, прыжки, взрывы", "脚步、跳跃、爆炸"],
    ["Colpi a segno e avvisi", "Hits and alerts", "Impactos y avisos", "Acertos e avisos", "Попадания и сигналы", "命中与提示"],
    ["Musica e ambiente", "Music and ambience", "Música y ambiente", "Música e ambiente", "Музыка и окружение", "音乐与环境"],
    ["premi un tasto...", "press a key...", "pulsa una tecla...", "pressione uma tecla...", "нажмите клавишу...", "请按键..."],
    ["Sensibilità stick: {}", "Stick sensitivity: {}", "Sensibilidad del stick: {}", "Sensibilidade do analógico: {}", "Чувствительность стика: {}", "摇杆灵敏度: {}"],
    ["Inverti asse verticale: {}", "Invert vertical axis: {}", "Invertir eje vertical: {}", "Inverter eixo vertical: {}", "Инвертировать вертикаль: {}", "反转垂直轴: {}"],
    ["Mira assistita controller: {}", "Controller aim assist: {}", "Ayuda de puntería (mando): {}", "Assistência de mira (controle): {}", "Помощь прицела (геймпад): {}", "手柄辅助瞄准: {}"],
    ["Intensità mira: {}%", "Assist strength: {}%", "Intensidad de ayuda: {}%", "Intensidade da assistência: {}%", "Сила помощи: {}%", "辅助强度: {}%"],
    ["MOVIMENTO · Stick sinistro", "MOVE · Left stick", "MOVER · Stick izquierdo", "MOVER · Analógico esquerdo", "ДВИЖЕНИЕ · левый стик", "移动 · 左摇杆"],
    ["MIRA · Stick destro  FUOCO · RT", "AIM · Right stick  FIRE · RT", "APUNTAR · Stick derecho  DISPARAR · RT", "MIRAR · Analógico direito  ATIRAR · RT", "ПРИЦЕЛ · правый стик  ОГОНЬ · RT", "瞄准 · 右摇杆  开火 · RT"],
    ["SALTO · A / X", "JUMP · A / X", "SALTAR · A / X", "PULAR · A / X", "ПРЫЖОК · A / X", "跳跃 · A / X"],
    ["STATISTICHE GENERALI", "OVERALL STATS", "ESTADÍSTICAS GENERALES", "ESTATÍSTICAS GERAIS", "ОБЩАЯ СТАТИСТИКА", "总体统计"],
    ["Ore giocate: {}", "Hours played: {}", "Horas jugadas: {}", "Horas jogadas: {}", "Часов в игре: {}", "游戏时长（小时）: {}"],
    ["Eliminazioni: {}     Morti: {}", "Kills: {}     Deaths: {}", "Bajas: {}     Muertes: {}", "Abates: {}     Mortes: {}", "Убийства: {}     Смерти: {}", "击杀: {}     死亡: {}"],
    ["Headshot: {} ({}%)", "Headshots: {} ({}%)", "Tiros a la cabeza: {} ({}%)", "Tiros na cabeça: {} ({}%)", "В голову: {} ({}%)", "爆头: {} ({}%)"],
    ["Colpi sparati: {}", "Shots fired: {}", "Disparos: {}", "Tiros disparados: {}", "Выстрелов: {}", "开火次数: {}"],
    ["Statistiche salvate in locale", "Stats are saved on this PC", "Estadísticas guardadas en este PC", "Estatísticas salvas neste PC", "Статистика хранится на этом ПК", "统计数据保存在本机"],
    ["premi e ripremi", "toggle", "pulsar y repetir", "alternar", "переключение", "按键切换"],
    ["tieni premuto", "hold", "mantener", "segurar", "удержание", "按住"],
    ["Sensibilità con mirino: {}%", "Sight sensitivity: {}%", "Sensibilidad con mira: {}%", "Sensibilidade com mira: {}%", "Чувствительность в прицеле: {}%", "瞄具灵敏度: {}%"],
    ["Sensibilità cecchino: {}%", "Sniper sensitivity: {}%", "Sensibilidad francotirador: {}%", "Sensibilidade do sniper: {}%", "Чувствительность снайпера: {}%", "狙击灵敏度: {}%"],
    ["Mirino MP5K/M4: {}", "MP5K/M4 sight: {}", "Mira MP5K/M4: {}", "Mira MP5K/M4: {}", "Прицел MP5K/M4: {}", "MP5K/M4 瞄具: {}"],
    ["Cannocchiale: {}", "Scope: {}", "Mira telescópica: {}", "Luneta: {}", "Оптика: {}", "瞄准镜: {}"],
    ["Zoom mirino: {}x", "Sight zoom: {}x", "Zoom de mira: {}x", "Zoom da mira: {}x", "Увеличение прицела: {}x", "瞄具倍率: {}x"],
    ["Zoom cecchino: {}x", "Sniper zoom: {}x", "Zoom francotirador: {}x", "Zoom do sniper: {}x", "Увеличение оптики: {}x", "狙击倍率: {}x"],
    ["Senza mira: {}", "Hip fire: {}", "Sin apuntar: {}", "Sem mirar: {}", "Без прицела: {}", "腰射准星: {}"],
    ["Dimensione: {}", "Size: {}", "Tamaño: {}", "Tamanho: {}", "Размер: {}", "大小: {}"],
    ["Spazio: {}", "Gap: {}", "Separación: {}", "Espaçamento: {}", "Зазор: {}", "间距: {}"],
    ["Colore: {}", "Color: {}", "Color: {}", "Cor: {}", "Цвет: {}", "颜色: {}"],
    ["Con mirino: {}", "When aiming: {}", "Al apuntar: {}", "Ao mirar: {}", "В прицеле: {}", "瞄准时: {}"],
    ["Colore con mirino: {}", "Aiming color: {}", "Color al apuntar: {}", "Cor ao mirar: {}", "Цвет в прицеле: {}", "瞄准时颜色: {}"],
    ["BENVENUTO IN QUACHER", "WELCOME TO QUACHER", "BIENVENIDO A QUACHER", "BEM-VINDO AO QUACHER", "ДОБРО ПОЖАЛОВАТЬ В QUACHER", "欢迎来到 QUACHER"],
    ["NOME GIOCATORE", "PLAYER NAME", "NOMBRE DE JUGADOR", "NOME DO JOGADOR", "ИМЯ ИГРОКА", "玩家名称"],
    ["Scegli il nome che ti rappresenterà in partita.", "Choose the name shown in matches.", "Elige el nombre que verán en la partida.", "Escolha o nome que aparecerá nas partidas.", "Выберите имя, которое увидят в игре.", "选择你在对局中显示的名称。"],
    ["SALVA", "SAVE", "GUARDAR", "SALVAR", "СОХРАНИТЬ", "保存"],
    ["ANNULLA", "CANCEL", "CANCELAR", "CANCELAR", "ОТМЕНА", "取消"],
    ["Nessuna connessione di rete", "No network connection", "Sin conexión de red", "Sem conexão de rede", "Нет подключения к сети", "没有网络连接"],
    ["Il codice ha 8 caratteri", "The code has 8 characters", "El código tiene 8 caracteres", "O código tem 8 caracteres", "В коде 8 символов", "代码为 8 个字符"],
    ["CGNAT: da internet non sei raggiungibile, usa Tailscale. In LAN: {}", "CGNAT: you can't be reached from the internet, use Tailscale. LAN: {}", "CGNAT: no se te puede alcanzar desde internet, usa Tailscale. En LAN: {}", "CGNAT: você não é alcançável pela internet, use o Tailscale. Na LAN: {}", "CGNAT: к вам нельзя подключиться из интернета, используйте Tailscale. LAN: {}", "CGNAT：无法从互联网连接到你，请使用 Tailscale。局域网: {}"],
    ["Internet: {}   Stessa rete: {}", "Internet: {}   Same network: {}", "Internet: {}   Misma red: {}", "Internet: {}   Mesma rede: {}", "Интернет: {}   Та же сеть: {}", "互联网: {}   同一网络: {}"],
    ["Porta NON aperta: usa Tailscale o inoltra UDP {}. In LAN: {}", "Port NOT open: use Tailscale or forward UDP {}. LAN: {}", "Puerto NO abierto: usa Tailscale o redirige UDP {}. En LAN: {}", "Porta NÃO aberta: use o Tailscale ou redirecione UDP {}. Na LAN: {}", "Порт НЕ открыт: используйте Tailscale или пробросьте UDP {}. LAN: {}", "端口未开放：请使用 Tailscale 或转发 UDP {}。局域网: {}"],
    ["{} KILL", "{} KILLS", "{} BAJAS", "{} ABATES", "ФРАГИ: {}", "{} 击杀"],
    ["KILL", "KILLS", "BAJAS", "ABATES", "ФРАГИ", "击杀"],
    ["MORTI", "DEATHS", "MUERTES", "MORTES", "СМЕРТИ", "死亡"],
    ["HS", "HS", "HS", "HS", "ХС", "爆头"],
    ["VOTAZIONE MAPPA TRA {}", "MAP VOTE IN {}", "VOTACIÓN DE MAPA EN {}", "VOTAÇÃO DE MAPA EM {}", "ГОЛОСОВАНИЕ ЧЕРЕЗ {}", "{} 秒后投票选图"],
    ["VOTA LA PROSSIMA MAPPA", "VOTE FOR THE NEXT MAP", "VOTA EL SIGUIENTE MAPA", "VOTE NO PRÓXIMO MAPA", "ГОЛОСУЙТЕ ЗА КАРТУ", "投票选择下一张地图"],
    ["Categoria: {}", "Category: {}", "Categoría: {}", "Categoria: {}", "Категория: {}", "分类: {}"],
    ["Scegli una categoria", "Choose a category", "Elige una categoría", "Escolha uma categoria", "Выберите категорию", "选择分类"],
    ["{} mappe", "{} maps", "{} mapas", "{} mapas", "Карт: {}", "{} 张地图"],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ogni_traduzione_ha_gli_stessi_segnaposto_e_non_ci_sono_doppioni() {
        let mut seen = std::collections::HashSet::new();
        for row in TABLE {
            assert!(seen.insert(row[0]), "doppione: {}", row[0]);
            for t in row { assert!(!t.is_empty() && t.matches("{}").count() == row[0].matches("{}").count(), "{}: {t}", row[0]); }
        }
    }

    #[test]
    fn armi_handicap_e_difficolta_sono_tradotti() {
        let names = crate::game::WEAPONS.iter().map(|w| w.0).filter(|n| !["MP5K", "Ray-Gun"].contains(n))
            .chain(crate::game::HANDICAP_NAMES).chain(crate::game::LEVELS.iter().map(|l| l.0));
        for name in names { assert!(INDEX.contains_key(name), "manca: {name}"); }
    }
}
