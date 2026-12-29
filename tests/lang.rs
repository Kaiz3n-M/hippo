//! Memories and prompts in other languages, as a user meets them: through the
//! command line and the hooks. Keyword-only and offline.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let d = std::env::temp_dir().join(format!("hippo-lang-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Home(d)
    }

    fn run(&self, args: &[&str], stdin: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_hippo-mem"))
            .args(args)
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .env("USERPROFILE", &self.0)
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HIPPO_HOME", self.0.join("home"))
            .env("HIPPO_DB", self.0.join("m.db"))
            .env("HIPPO_NO_MODEL", "1")
            .env("HIPPO_NAMESPACE", "work")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "hippo {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }

    fn hook(&self, prompt: &str) -> String {
        let input = serde_json::json!({ "prompt": prompt, "cwd": self.0, "session_id": "s" });
        self.run(&["hook", "prompt"], &input.to_string())
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// (memories, a question, a word of the memory that answers it, an unrelated prompt)
type Case = (&'static str, [&'static str; 3], &'static str, &'static str, &'static str);

const CASES: &[Case] = &[
    (
        "zh",
        ["生产数据库每天凌晨三点备份到对象存储", "登录令牌十五分钟后过期", "前端组件用故事书写文档"],
        "生产数据库什么时候备份？",
        "凌晨三点",
        "推荐几部适合周末看的喜剧电影",
    ),
    (
        "ja",
        [
            "本番データベースは毎朝三時にバックアップされる",
            "ログイントークンは十五分で失効する",
            "画面の部品はStorybookで文書化する",
        ],
        "本番データベースのバックアップはいつですか？",
        "三時",
        "週末におすすめの喜劇映画を教えてください",
    ),
    (
        "ko",
        [
            "운영 데이터베이스는 매일 새벽 세 시에 백업한다",
            "로그인 토큰은 십오 분 뒤에 만료된다",
            "화면 부품은 스토리북으로 문서화한다",
        ],
        "운영 데이터베이스 백업은 언제 하나요?",
        "새벽 세 시",
        "주말에 볼 만한 코미디 영화 추천해 줘",
    ),
    (
        "ru",
        [
            "Рабочая база данных копируется в хранилище каждую ночь в три часа",
            "Токен входа истекает через пятнадцать минут",
            "Компоненты интерфейса описаны в Storybook",
        ],
        "Когда копируются рабочие базы данных?",
        "в три часа",
        "Посоветуй хорошую комедию на выходные",
    ),
];

#[test]
fn the_prompt_hook_answers_in_the_language_of_the_memories() {
    for (lang, memories, question, answer, other) in CASES {
        let h = Home::new(lang);
        for m in memories {
            h.run(&["remember", m], "");
        }
        // Japanese and Russian have recall, but no prompt hook of their own.
        if matches!(*lang, "zh" | "ko") {
            let said = h.hook(question);
            assert!(said.contains(answer), "{lang}: {said:?}");
        }
        let found = h.run(&["recall", question], "");
        assert!(found.lines().next().is_some_and(|l| l.contains(answer)), "{lang}: {found:?}");
        let said = h.hook(other);
        assert!(!memories.iter().any(|m| said.contains(m)), "{lang}: {said:?}");
    }
}

#[test]
fn lasting_statements_are_captured_and_passing_ones_are_not() {
    let h = Home::new("capture");
    let say = |prompt: &str| h.run(&["extract"], &format!("{}\n", serde_json::json!(prompt)));
    for (kept, text) in [
        ("从现在起提交信息一律用英文写", "提交信息一律用英文写"),
        ("Merk dir, dass wir Releases nur dienstags ausliefern", "Releases nur dienstags"),
        ("A partir de ahora usamos siempre pnpm en este proyecto", "pnpm"),
        ("覚えておいて、コミットメッセージは必ず英語で書く", "必ず英語で書く"),
    ] {
        assert!(say(kept).contains(text), "{kept}: {}", say(kept));
    }
    for passing in
        ["Warum schlägt der Test heute immer fehl?", "这个函数为什么总是报错？", "Hoy el test falla siempre"]
    {
        assert_eq!(say(passing).trim(), "", "{passing}");
    }
}

/// "function", "example" and the like are in every other request: a memory that
/// shares only them with a prompt is not shown.
#[test]
fn general_words_alone_do_not_make_the_hook_speak() {
    for (lang, memory, prompt) in [
        (
            "fr",
            "Les fonctions Python doivent avoir des annotations de type",
            "Explique-moi une fonction Python avec un exemple simple",
        ),
        (
            "de",
            "Jede Funktion im Skript bekommt einen Test",
            "Schreib mir bitte eine Funktion für ein kleines Skript",
        ),
        ("zh", "临时脚本里的函数也要写类型注解", "请帮我写一个函数，把列表里的重复元素删除"),
        ("ko", "파이썬 함수에는 항상 타입 힌트를 단다", "목록을 정렬하는 파이썬 함수를 하나 작성해 줘"),
    ] {
        let h = Home::new(&format!("general-{lang}"));
        h.run(&["remember", memory], "");
        let said = h.hook(prompt);
        assert!(!said.contains(memory), "{lang}: {said:?}");
    }
}
