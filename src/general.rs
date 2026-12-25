//! Words that say little of what a message is about: those of asking for work,
//! of programming in general, numbers and times. In a store of fifty notes
//! "function" or "three" is as rare as a name, and a note that shares only
//! such a word with a prompt is hardly ever what it needs. They count for
//! ranking as before, but are no reason for the prompt hook to speak.

use crate::lang::Lang;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// The same in every language.
const TOOLS: &str = "git github commit commits branch merge rebase push pull request docker container containers kubernetes linux macos windows \
    python javascript typescript java rust go golang php ruby kotlin swift bash shell script scripts node nodejs npm react vue angular css \
    html http https rest api apis url json yaml xml csv excel sql regex array arrays string strings list lists map loop thread threads async \
    await promise const let var null test tests unit bug bugs error errors log logs server client backend frontend web app apps email mail \
    file files code online internet pc laptop smartphone chatgpt ai ok max min px kb mb gb ms am pm uhr";

#[rustfmt::skip]
const WORDS: &[(Lang, &str)] = &[
    (Lang::De, "funktion funktionen funktioniert funktionieren datei dateien skript programm programme fehler fehlermeldung zeile zeilen \
        spalte spalten tabelle tabellen datenbank abfrage abfragen anfrage anfragen antwort antworten liste listen wert werte schlüssel \
        variable variablen objekt objekte klasse klassen typ typen schleife ausdruck ausdrücke regulär reguläre regulären ordner verzeichnis \
        pfad name namen nachricht nachrichten text texte wort wörter satz sätze absatz seite seiten bild bilder knopf button fenster \
        bildschirm element elemente komponente komponenten anwendung projekt version versionen einstellung einstellungen speicher prozess \
        prozesse befehl befehle ausgabe eingabe format formate datum daten zahl zahlen nummer nummern summe duplikate doppelt doppelte \
        ändern ändere geändert änderung änderungen entfernen entferne löschen lösche hinzufügen füge ersetzen sortieren sortiere sortiert \
        umwandeln wandle konvertieren prüfen prüfe prüft überprüfen testen laden lädt lesen lies öffnen speichern starten startet start \
        laufen läuft läufst ausführen installieren einrichten richte konfigurieren berechnen berechne berechnet vergleichen vergleich \
        optimieren verbessern finden finde findet suchen suche sucht lösen lösung problem probleme ursache ursachen grund gründe schritt \
        schritte schrittweise beispiele tipp tipps vorschlag vorschläge vorschlagen formuliere formulieren übersetze übersetzen übersetzung \
        zusammenfassen fasse zusammen erstelle erstellen plane planen macht mache machst tun tut geht gehen gehe kommt kommen steht stehen \
        bleibt bleiben nimmt nehme nehmen gibt lassen lässt passiert bekomme bekommen halten hält sieht aussehen beginnen anfangen \
        kannst könntest könnte könnten sollte sollten sollst möchte möchten würde würden darf dürfen will wollen muss müssen \
        jemand jemanden alles alle allen viele vielen viel wenig wenige wenigen mehrere einige anderen andere anderer gleich gleiche gleichen \
        verschiedene bestimmte wieder weiter neu neue neuen neuer neues alt alte alten älter älteren groß große großen klein kleine kleinen \
        lang lange langen kurz schnell schneller langsam leicht einfach richtig falsch wichtig möglich automatisch genau ungefähr ganz \
        eigentlich plötzlich ständig sofort später früher früh spät erst erste ersten zweite zweiten letzte letzten nächste nächsten \
        tag tage tagen täglich woche wochen wöchentlich monat monate monaten monatlich jahr jahre jahren jährlich stunde stunden minute minuten \
        sekunde sekunden morgen abend abends morgens mittag nacht wochenende heute gestern montag dienstag mittwoch donnerstag freitag samstag \
        sonntag januar februar märz april mai juni juli august september oktober november dezember uhrzeit zeit mal zwei drei vier fünf sechs \
        sieben acht neun zehn zwölf zwanzig dreißig fünfzig hundert tausend euro prozent leute person personen menschen deutsch deutsche englisch englische \
        du dich dir deine dein ihn ihm ihnen e pro ins ans beim vom zum zur ab gegen während bereits überhaupt daraus dafür dazu dabei damit \
        davon darauf dann also etwa je sowie sogar trotzdem obwohl woran wofür womit wozu warum weshalb wieso arbeit arbeiten arbeitet haus"),
    (Lang::Es, "función funciones funciona funcionan funcionar archivo archivos fichero ficheros programa programas fallo fallos falla línea \
        líneas fila filas columna columnas tabla tablas base datos consulta consultas petición peticiones respuesta respuestas lista listas \
        valor valores clave claves variable variables objeto objetos clase clases tipo tipos bucle expresión expresiones regular regulares \
        carpeta carpetas directorio ruta rutas nombre nombres mensaje mensajes texto textos palabra palabras frase frases párrafo página \
        páginas imagen imágenes botón ventana pantalla elemento elementos componente componentes aplicación aplicaciones proyecto proyectos \
        versión versiones configuración ajuste ajustes memoria proceso procesos comando comandos salida entrada formato formatos fecha fechas \
        número números suma duplicado duplicados duplicadas contenedor contenedores servidor cliente cálculo prueba pruebas unitarias unitaria \
        cambiar cambia cambio cambios cambié quitar quita eliminar elimina borrar borra añadir añade reemplazar ordenar ordena convertir \
        convierte convierta revisar revisa comprobar comprueba validar valida valide leer lee lea abrir abre guardar guarda iniciar empezar \
        empiezo empieza comenzar ejecutar ejecuta instalar instala configurar configura configuro calcular calcula calcule comparar compara \
        optimizar optimiza mejorar mejora encontrar encuentra encuentre buscar busca resolver resuelve solución problema problemas causa \
        causas razón motivo paso pasos consejo consejos sugerencia propuesta propón proponer redacta redactar traduce traducir traducción \
        resume resumir resumen organizar organiza planificar planifica preparar prepara hacer hace hago hice hizo hecho poner pone pongo \
        pasar pasa quedar queda quede quedarse volver vuelve tener tengas llevar lleva llevo dar da salir sale ir voy va van usar use usando \
        usarla incluir incluya incluyendo mostrar evitar perder parar suele suelen pedir pido seguir sigue dejar deja mantener \
        puede pueden puedes podría podrías debería deberían quiero quisiera gustaría tengo tienes hay haya sea sean son era ser estar estaba \
        alguien algo nada nadie todos todas todo toda cada varios varias otro otra otros otras mismo misma mismos mismas mucho mucha muchos \
        muchas poco poca pocos pocas demasiado demasiada demasiados bastante más menos tan tanto casi solo sólo único nuevo nueva nuevos \
        nuevas viejo vieja antiguo antigua grande grandes pequeño pequeña pequeños largo larga rápido rápida lento lenta fácil sencillo \
        sencilla difícil correcto correctamente importante posible automático automática automáticamente exactamente claro clara general \
        primero primera primer último última últimos segundo segunda siguiente anterior ahora luego después antes durante mientras hasta \
        todavía aún ya siempre nunca vez veces día días diario semana semanas semanal mes meses mensual año años hora horas minuto minutos \
        mañana tarde tardes noche noches hoy ayer lunes martes miércoles jueves viernes sábado domingo domingos enero febrero marzo abril mayo \
        junio julio agosto septiembre octubre noviembre diciembre tiempo uno dos tres cuatro cinco seis siete ocho nueve diez doce quince \
        veinte treinta cincuenta cien mil euros porcentaje persona personas gente español españoles inglés favor allí aquí ahí trabajo trabajar \
        trabaja casa mí ti le les lo se nos te unos unas dentro fuera sobre contra según"),
    (Lang::Fr, "fonction fonctions fonctionne fonctionnent fonctionner fichier fichiers programme programmes erreur erreurs ligne lignes \
        colonne colonnes table tables tableau tableaux base bases données requête requêtes réponse réponses liste listes valeur valeurs clé \
        clés variable variables objet objets classe classes type types boucle expression expressions régulière régulières régulier dossier \
        dossiers répertoire chemin nom noms message messages texte textes mot mots phrase phrases paragraphe page pages image images bouton \
        fenêtre écran élément éléments composant composants application applications projet projets version versions configuration réglage \
        réglages paramètre paramètres mémoire processus commande commandes sortie entrée format formats date dates nombre nombres numéro \
        numéros somme doublon doublons conteneur conteneurs serveur client calcul unitaire unitaires modification modifications changer \
        change changement supprimer supprime supprimant ajouter ajoute remplacer remplace trier trie convertir convertis convertit vérifier \
        vérifie valider valide lire lis lit ouvrir enregistrer lancer lance démarrer démarre commencer commence exécuter installer installe \
        configurer configure calculer calcule comparer compare optimiser optimise améliorer trouver trouve chercher cherche résoudre résous \
        solution problème problèmes cause causes raison raisons étape étapes conseil conseils proposition propose proposer traduis traduire \
        traduction résume résumer organiser préparer prépare planifier faire fais fait faut faudrait mettre met mets passer passe rester \
        reste revenir revient avoir être aller va vais vont venir vient prendre prend perdre perd devenir devient utiliser utilise utilisant \
        gérer gère éviter garder gardant arrêter arrête arrêt annuler comprendre comprends corriger corrige corrigé dois doit doivent peux \
        peut peuvent pourrais pourrait veux veut voudrais aimerais suis es est sont était avait avais ai as a ont soit \
        moi toi lui leur leurs me te se à au aux y en pour par puis une un quelques quelque plusieurs chaque chacun tous toutes tout toute \
        autre autres même mêmes beaucoup peu trop assez plus moins très seul seule seulement nouveau nouvelle nouveaux nouvelles vieux \
        vieille ancien ancienne grand grande grands gros grosse petit petite petits long longue rapide rapidement lent lente facile simple \
        difficile correct correctement important possible automatique automatiquement exactement concret concrète clair claire poli polie \
        généralement régulièrement premier première premiers dernier dernière derniers prochain prochaine suivant suivante maintenant \
        ensuite après avant pendant depuis jusque encore déjà toujours jamais jour jours quotidien semaine semaines mois année années an \
        ans heure heures minute minutes seconde secondes matin soir soirée soirées nuit midi aujourd hier demain lundi mardi mercredi jeudi \
        vendredi samedi dimanche janvier février mars avril mai juin juillet août septembre octobre novembre décembre temps deux trois \
        quatre cinq six sept huit neuf dix douze quinze vingt trente cinquante cent cents mille euros personne personnes gens français \
        française anglais anglaise travail travailler travaille maison plaît svp dans chez sous vers contre entre afin alors aussi comment \
        lequel laquelle lesquels parce"),
    (Lang::It, "funzione funzioni funziona funzionano funzionare cartella cartelle programma programmi errore errori riga righe colonna \
        colonne tabella tabelle base dati dato query richiesta richieste risposta risposte lista liste elenco valore valori chiave chiavi \
        variabile variabili oggetto oggetti classe classi tipo tipi ciclo espressione espressioni regolare regolari percorso nome nomi \
        messaggio messaggi testo testi parola parole frase frasi paragrafo pagina pagine immagine immagini pulsante bottone finestra schermo \
        elemento elementi componente componenti applicazione applicazioni progetto progetti versione versioni configurazione impostazione \
        impostazioni memoria processo processi comando comandi terminale uscita formato formati data date numero numeri somma duplicato \
        duplicati duplicate codice unitario unitari modifica modifiche cambiare cambia cambiamento togliere togli rimuovere rimuovi \
        eliminare elimina cancellare aggiungere aggiungi sostituire ordinare ordina ordinate convertire converti converte controllare \
        controlla verificare verifica validare leggere leggi legge aprire apri salvare salva avviare avvia iniziare inizia iniziato \
        cominciare eseguire esegui installare installa configurare configura configuro calcolare calcola calcoli confrontare confronta \
        ottimizzare ottimizza migliorare trovare trova trovi cercare cerca risolvere risolvo soluzione problema problemi causa cause motivo \
        ragione passo passaggi consiglio suggerimento proponi proporre traduci tradurre traduzione riassumi riassunto organizzare preparare \
        prepara prepari pianificare fare fai faccio fa fatto mettere metti passare passa restare resta tornare torna diventare diventa \
        gestire gestisci evitare tenere tengo perdere smettere partire stare sto sta stai capire capisco usare usa usando dare avere \
        puoi può posso possono potresti potrebbe devo deve devi dovrei dovrebbe voglio vorrei ho hai sia siano era essere conviene serve \
        qualcuno qualcosa niente nulla nessuno tutti tutte tutto tutta ogni alcuni alcune qualche altro altra altri altre stesso stessa \
        stessi molto molta molti molte poco poca pochi poche troppo troppa abbastanza più meno quasi solo unico nuovo nuova nuovi nuove \
        vecchio vecchia vecchi grande grandi piccolo piccola piccoli lungo lunga breve veloce velocemente lento lenta facile semplici \
        difficile corretto correttamente importante possibile automatico automatica automaticamente esattamente chiaro chiara concreto \
        primo prima primi ultimo ultima ultimi ultime prossimo prossima successivo ora adesso subito poi dopo durante mentre ancora già \
        sempre mai continuamente volta volte giorno giorni settimana settimane mese mesi anno anni ora ore minuto minuti secondo secondi \
        mattina mattino pomeriggio sera sere notte oggi ieri domani lunedì martedì mercoledì giovedì venerdì sabato domenica gennaio \
        febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre tempo due tre quattro cinque sei sette otto \
        nove dieci dodici quindici venti trenta cinquanta cento mille euro persona persone gente italiano italiani italiana inglese favore \
        lavoro lavorare lavora casa me te mi ti ci vi lo la le li gli su per qual quale dentro fuori sopra sotto verso contro entro circa"),
    (Lang::Pt, "função funções funciona funcionam funcionar ficheiro ficheiros arquivo arquivos programa programas erro erros falha linha \
        linhas coluna colunas tabela tabelas base banco dados consulta consultas pedido pedidos requisição requisições resposta respostas \
        lista listas valor valores chave chaves variável variáveis objeto objetos classe classes tipo tipos ciclo laço expressão expressões \
        regular regulares pasta pastas diretório caminho nome nomes mensagem mensagens texto textos palavra palavras frase frases parágrafo \
        página páginas imagem imagens botão janela ecrã tela elemento elementos componente componentes aplicação aplicações aplicativo \
        projeto projetos projecto versão versões configuração configurações memória processo processos comando comandos saída entrada \
        formato formatos data datas número números soma duplicado duplicados duplicadas repetidos contentor contentores contêiner servidor \
        cliente código códigos cálculo teste testes unitário unitários alteração alterações mudar muda mudança alterar altera remover remove \
        remova eliminar apagar apaga adicionar adiciona acrescentar substituir ordenar ordena converter converte converta verificar verifica \
        validar valida valide ler lê leia abrir abre guardar guarda salvar gravar iniciar começar começa começo executar executa correr corre \
        corra rodar roda instalar instala configurar configura configuro calcular calcula calcule comparar compara otimizar otimiza melhorar \
        melhora encontrar encontra procurar procura buscar resolver resolve resolvo solução problema problemas causa causas razão motivo passo \
        passos dica dicas conselho sugestão sugestões propõe traduz traduzir traduza tradução resume resumir resumo organizar organiza \
        planear planejar preparar prepara redigir redige fazer faz faço fiz feito pôr põe pôs colocar coloca passar passa ficar fica voltar \
        volta tornar chamar chamada terminar termina arrancar perder perde tirar tira manter evitar deixar deixa usar use usando utilizar \
        juntar aceitar gerir dar dás ir vou vai vão ver vejo pode podem podes posso poderia podias deve devem devo deveria devia quero queria \
        gostava gostaria preciso tenho tens tem têm tivesse seja sejam era ser estar estou \
        alguém algo nada ninguém todos todas todo toda tudo cada vários várias outro outra outros outras mesmo mesma mesmos muito muita \
        muitos muitas pouco pouca poucos poucas demasiado bastante mais menos quase só único novo nova novos novas velho velha antigo antiga \
        grande grandes pequeno pequena pequenos longo longa rápido rápida lento lenta fácil simples difícil correto corretamente importante \
        possível automático automática automaticamente exatamente claro clara geral principal principais maior menor primeiro primeira \
        primeiros último última últimos segundo segunda próximo próxima próximas seguinte agora logo depois antes durante enquanto ainda já \
        sempre nunca vez vezes dia dias diário semana semanas semanal mês meses mensal mensais ano anos hora horas minuto minutos manhã tarde \
        tardes noite noites hoje ontem amanhã terça quarta quinta sexta feira sábado domingo domingos janeiro fevereiro março abril maio junho \
        julho agosto setembro outubro novembro dezembro tempo dois duas três quatro cinco seis sete oito nove dez doze quinze vinte trinta \
        cinquenta cem mil euros reais pessoa pessoas gente português portugueses portuguesa inglês favor aqui ali lá trabalho trabalhar \
        trabalha casa me te se lhe nos vos lo la dentro fora fim sobre contra segundo há e o a com"),
    (Lang::Ru, "функция функции функцию файл файлы программа программы ошибка ошибку ошибки строка строку строки столбец столбик колонка \
        таблица таблицу таблицы база базы данные данных запрос запросы ответ ответы список списки значение ключ ключи переменная объект \
        объекта класс тип типы цикл выражение регулярное папка папке папки каталог путь имя название сообщение текст слово слова фраза \
        предложение абзац страница страницы картинка изображение кнопка окно экран элемент элементы компонент компоненты приложение \
        приложения проект проекта версия настройка настройки настроить память процесс процессы команда команду команды командной вывод \
        вывести ввод формат форматы дата даты дате число числа номер номера сумма дубликат дубликаты повтор контейнер сервер серверу клиент \
        код коде коды тест тесты скрипт замыкание метод библиотека пакет изменить изменение изменения менять удалить удаляет удали добавить \
        добавь заменить отсортировать сортировка преобразовать конвертировать проверить проверяет проверь прочитать читает читать открыть \
        открывается сохранить запустить запускается запуск начать начинать выполнить работать работает установить посчитать считает считают \
        вычислить сравнить сравни ускорить оптимизировать улучшить найти находит искать ищет решить решение проблема причина причины шаг \
        шагам совет советы вариант варианты придумай переведи перевести перевод составь составить подскажи расскажи сократи опиши \
        подготовить использовать используя получить возвращает вернуть отличается отличие завершается падает зависает переименовать \
        отменить исправить исправь разобраться понять стоит следует должен должна должно мочь могу может можешь хотелось \
        кто что всё все всего весь вся несколько каждый каждую каждого другой другие один одна одно одним одного сам самому само самый \
        много мало меньше больше более менее очень слишком почти новый новая новое новые старый старая старые большой большая большие \
        маленький небольшой небольшого длинный короткий быстро быстрый медленно медленный легкий лёгкий трудный правильно неправильно важно \
        возможно автоматически автоматический точно примерно обычный отдельный нужный первый первая первое первые первыми последний последние \
        следующий сначала затем потом сразу сейчас уже ещё пока раньше позже перед после время времени раз день дня дней неделя неделю \
        недели месяц месяца месяцев год года лет час часа часов минута минут секунда утро утром утрам вечер вечером ночь сегодня вчера \
        завтра понедельник вторник среда среду четверг пятница пятницу суббота воскресенье выходные январь февраль март апрель май июнь \
        июль август сентябрь октябрь ноябрь декабрь два две двух три трёх четыре пять шесть семь восемь девять десять двенадцать двадцать \
        тридцать пятьдесят сто тысяча рублей процент человек человеку людей люди русский английский вежливо коротко оно она они ему ей им \
        работа работы рабочий дом дома такое такой такая"),
    (Lang::Zh, "函数 文件 文件夹 脚本 程序 代码 错误 报错 异常 行 列 表格 数据 数据库 查询 请求 响应 返回 列表 数组 变量 对象 类型 循环 正则 正则表达式 \
        表达式 匹配 目录 路径 名字 名称 消息 文本 文字 单词 句子 段落 页面 图片 按钮 窗口 屏幕 元素 组件 应用 项目 版本 设置 配置 内存 进程 线程 命令 \
        命令行 输出 输入 格式 日期 数字 数量 号码 总和 重复 容器 镜像 服务器 服务 客户端 接口 测试 单元测试 修改 改成 更新 删除 去掉 添加 增加 替换 排序 \
        转换 转成 检查 验证 校验 读取 打开 保存 启动 开始 运行 执行 安装 计算 比较 对比 优化 改进 查找 找出 解决 原因 理由 步骤 建议 技巧 翻译 翻译成 总结 \
        整理 安排 计划 准备 创建 生成 实现 使用 处理 设计 调试 排查 出现 显示 变成 完成 继续 停止 避免 失败 成功 正常 每次 每天 每周 每月 每年 \
        今天 明天 昨天 早上 上午 中午 下午 晚上 周末 周一 周二 周三 周四 周五 周六 周日 星期 时间 小时 分钟 秒 最近 之前 之后 以前 以后 \
        一月 二月 三月 四月 五月 六月 七月 八月 九月 十月 十一月 十二月 月份 一次 两次 两个 三个 四个 五个 一天 两天 三天 一周 两周 一年 \
        所有 全部 部分 其他 不同 相同 一样 自己 别人 大家 有人 适合 合适 常见 常用 具体 详细 简短 清楚 正确 重要 可能 自动 直接 一直 总是 经常 \
        突然 完全 非常 比较 特别 新的 旧的 大小 长度 快速 工作 公司 朋友 中文 英文 英语 礼貌 语气 内容 功能 工具 软件 系统 电脑 手机 网站 网页 网络 \
        用户 开发 编写 编程 语言 原理 概念 情况 效果 结果 状态 规则 只能 不能 没有 不会 不要 帮忙 讲讲 试试 一点 有点 通俗 初学者 新手"),
    (Lang::Ja, "関数 変数 文字 文字列 配列 要素 型 値 行 列 表 正規表現 表現 一致 重複 削除 追加 変更 変換 置換 並 並替 検索 確認 検証 実行 実装 起動 開始 終了 \
        停止 保存 読込 書込 出力 入力 表示 画面 設定 環境 環境構築 構築 処理 計算 比較 最適化 改善 解決 原因 理由 手順 仕組 意味 書方 使方 作成 生成 自動 \
        手動 複数 単体 結合 定期 定期的 共有 管理 開発 運用 動作 状態 結果 内容 形式 書式 名前 番号 数字 日付 日時 時間 時刻 分間 秒 今日 明日 昨日 毎日 毎週 毎月 \
        毎年 毎朝 毎晩 朝 昼 夜 週末 平日 週間 月曜 火曜 水曜 木曜 金曜 土曜 日曜 月曜日 火曜日 水曜日 木曜日 金曜日 土曜日 日曜日 年間 一月 数日 直前 直後 以上 \
        以下 以内 以外 一 二 三 四 五 六 七 八 九 十 百 千 万 一人 二人 三人 一度 二度 一回 一日 一行 一行ずつ 一緒 具体的 具体 初心者 初心者向 向 初 丁寧 \
        文面 文章 本文 翻訳 英語 日本語 要約 提案 候補 考 直 調 探 選 送 受 渡 動 止 起 消 残 増 減 切 開 閉 押 払 困 忘 覚 試 早 速 遅 重 軽 大 小 古 高 低 強 弱 \
        良 悪 正 誤 難 易 次 最初 最後 途中 全体 一部 両方 各 同 他 色 普通 基本 基礎 相手 友人 仕事 会社 家 毎回 結構 今後 新規 \
        ファイル フォルダ フォルダー ディレクトリ コード スクリプト プログラム エラー バグ テスト ユニットテスト データ データベース テーブル クエリ リクエスト \
        レスポンス サーバー サーバ クライアント ブラウザ ページ ボタン リスト キー ループ クラス オブジェクト メソッド コンポーネント アプリ プロジェクト バージョン \
        メッセージ コミット コミットメッセージ ブランチ コンテナ イメージ コマンド ターミナル ログ メモリ プロセス スレッド パス サイズ フォーマット テキスト \
        メール ツール システム ユーザー パソコン スマホ ネット サイト サンプル アイデア ポイント コツ レンダリング モック ライブラリ パッケージ インストール \
        ダウンロード アップデート デバッグ レビュー リファクタリング デザイン"),
    (Lang::Ko, "함수 파일 폴더 스크립트 프로그램 코드 오류 에러 버그 줄 행 열 표 테이블 데이터 데이터베이스 쿼리 요청 응답 목록 리스트 배열 변수 객체 타입 반복문 \
        정규식 정규표현식 표현식 표현 경로 이름 메시지 텍스트 글자 단어 문장 문단 페이지 이미지 버튼 화면 요소 컴포넌트 앱 어플 프로젝트 버전 설정 메모리 \
        프로세스 스레드 명령어 명령 터미널 출력 입력 형식 포맷 날짜 숫자 번호 개수 합계 중복 컨테이너 서버 클라이언트 테스트 단위 변경 수정 바꾸 바꿔 삭제 \
        지우 제거 추가 교체 정렬 변환 확인 검사 검증 읽 열기 저장 시작 실행 설치 계산 비교 최적화 개선 찾아 찾는 해결 원인 이유 단계 조언 아이디어 번역 \
        요약 정리 계획 준비 작성 생성 구현 처리 관리 개발 디버깅 동작 작동 발생 표시 완료 계속 중지 실패 성공 자동 자동으로 직접 매번 매일 매주 매달 매년 \
        오늘 내일 어제 아침 오전 점심 오후 저녁 밤 주말 평일 월요일 화요일 수요일 목요일 금요일 토요일 일요일 시간 분 초 최근 이전 이후 방금 전에 \
        일주일 이틀 사흘 하루 개월 두 세 네 다섯 여섯 일곱 여덟 아홉 열 한번 번째 전부 전체 일부 다른 같이 자기 자꾸 너무 정말 아주 매우 조금 많이 많은 \
        적은 새로운 새로 오래된 오래 큰 작은 긴 빠르게 빠른 느린 느려 쉽게 쉬운 어려운 정확한 정확히 중요한 가능한 일반적인 간단히 자세히 구체적인 구체적으로 \
        자연스러운 자연스럽게 정중한 정중하게 공손한 초보자 초보 회사 친구 사람 일 업무 한국어 영어 내용 기능 도구 시스템 컴퓨터 노트북 휴대폰 핸드폰 \
        사이트 웹 사용자 언어 개념 원리 상황 결과 상태 규칙 중에 정도 가지 만한 이메일 메일 자바스크립트 타입스크립트 파이썬 자바 리액트 도커 깃 커밋 \
        브랜치 이터 스트 습관 순서 크기 속도 소리 부탁 부탁해 고민 걱정 궁금 궁금해"),
];

/// Whether the word with this stem (or this pair of characters) says little.
pub fn is(lang: Lang, stem: &str) -> bool {
    static S: OnceLock<HashMap<Lang, OnceLock<HashSet<String>>>> = OnceLock::new();
    let all = S.get_or_init(|| WORDS.iter().map(|w| (w.0, OnceLock::new())).collect());
    // One- and two-digit numbers, years and the like tell no more.
    if stem.chars().all(|c| c.is_ascii_digit()) {
        return stem.len() <= 2;
    }
    all.get(&lang).is_some_and(|set| {
        set.get_or_init(|| {
            let own = WORDS.iter().filter(|w| w.0 == lang).flat_map(|w| w.1.split_whitespace());
            own.chain(TOOLS.split_whitespace()).flat_map(|w| crate::lang::stems(lang, w)).collect()
        })
        .contains(stem)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_words_are_known_in_every_form() {
        for (lang, text) in [
            (Lang::De, "Funktionen Dateien Python drei Wochen"),
            (Lang::Es, "funciones archivos semanas tres"),
            (Lang::Fr, "fonctions fichiers semaines régulières"),
            (Lang::It, "funzioni cartelle settimane tre"),
            (Lang::Pt, "funções ficheiros semanas três"),
            (Lang::Ru, "функций файлов недели"),
            (Lang::Zh, "正则表达式"),
            (Lang::Ja, "関数"),
            (Lang::Ko, "스크립트"),
        ] {
            let stems = crate::lang::stems(lang, &text.to_lowercase());
            assert!(!stems.is_empty() && stems.iter().all(|s| is(lang, s)), "{lang:?} {stems:?}");
        }
        for (lang, text) in [
            (Lang::De, "Rechnung"),
            (Lang::Fr, "vétérinaire"),
            (Lang::Zh, "备份"),
            (Lang::Ja, "請求"),
            (Lang::Ru, "прививка"),
        ] {
            assert!(crate::lang::stems(lang, &text.to_lowercase()).iter().all(|s| !is(lang, s)), "{text}");
        }
        assert!(is(Lang::De, "12") && !is(Lang::De, "8080"));
    }
}
