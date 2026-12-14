//! Labs › Single-pass dictation: its Labs card.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Single-pass dictation", ["Dyktowanie w jednym przebiegu", "单次完整听写", "一括音声入力", "Diktat in einem Durchgang", "Dictado en una sola pasada", "Диктування в один прохід"]),
    ("Transcribe each dictation in one whole pass after you stop instead of splitting at pauses. Keeps sentences whole across thinking pauses.", ["Transkrybuje każde dyktowanie w całości po zakończeniu zamiast dzielić je na pauzach. Zachowuje całe zdania mimo przerw na zastanowienie.", "停止后一次性完整转录整段听写，而不在停顿处拆分。即使停顿思考也能保持句子完整。", "停止後にポーズで分割せず、音声入力全体を一度に文字起こしします。考え込む間があっても文が途切れません。", "Transkribiert jedes Diktat nach dem Stoppen in einem Durchgang statt an Pausen zu trennen. Hält Sätze auch über Denkpausen hinweg zusammen.", "Transcribe cada dictado de una sola vez al terminar en lugar de dividirlo en las pausas. Mantiene las frases completas aunque te detengas a pensar.", "Транскрибує кожне диктування повністю за один прохід після зупинки замість поділу на паузах. Зберігає цілісність речень під час пауз на роздуми."]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Single-pass dictation", "Dictée en une seule passe"),
    (
        "Transcribe each dictation in one whole pass after you stop instead of splitting at pauses. Keeps sentences whole across thinking pauses.",
        "Transcrit chaque dictée d’un seul bloc une fois terminée au lieu de la découper aux pauses. Garde les phrases intactes pendant les pauses de réflexion.",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Single-pass dictation", "Ditado em uma única passada"),
    (
        "Transcribe each dictation in one whole pass after you stop instead of splitting at pauses. Keeps sentences whole across thinking pauses.",
        "Transcreve cada ditado de uma só vez ao parar em vez de dividir nas pausas. Mantém as frases inteiras durante pausas para pensar.",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Single-pass dictation", "Диктовка за один проход"),
    (
        "Transcribe each dictation in one whole pass after you stop instead of splitting at pauses. Keeps sentences whole across thinking pauses.",
        "Расшифровывает всю диктовку целиком после остановки вместо разбиения по паузам. Сохраняет предложения целыми во время пауз на размышление.",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Single-pass dictation", "Egymenetes diktálás"),
    (
        "Transcribe each dictation in one whole pass after you stop instead of splitting at pauses. Keeps sentences whole across thinking pauses.",
        "A leállítás után egyetlen menetben írja át a teljes diktálást a szüneteknél történő darabolás helyett. Gondolkodási szünetek közben is egyben tartja a mondatokat.",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Single-pass dictation", "Tek geçişli dikte"),
    (
        "Transcribe each dictation in one whole pass after you stop instead of splitting at pauses. Keeps sentences whole across thinking pauses.",
        "Duraklamalarda bölmek yerine durduktan sonra tüm dikteyi tek seferde yazıya döker. Düşünme duraklamalarında cümleleri bütün tutar.",
    ),
];
