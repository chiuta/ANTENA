# ANTENA — דראָט-אַנטענע לייזער קאָמפּאַטיבל מיט NEC-2 (מאָמענטן-מעטאָד) מיט אַ בראַוזער-פֿראָנט-ענד.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

ווערסיע: 0.1.0-alpha.1 · צולעצט אַפּדעיטעד: 2026-11-22

🌐 https://antena.chiuta.ro

## סטאַטוס

פֿרי סקעלעט (פּרע-אַלפֿאַ): דער ארבעטס-פּלאַץ (workspace) בויט זיך און די טעסטן גייען דורך אין CI. יעדער פּלאַנירטער פֿונקציע איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## פּלאַנירטער אומפֿאַנג

- פּאַרסן פֿון די איבעריקע NEC-2 קאַרטן (CM, CE, GE, EX, FR, RP, EN) און גיאָמעטריע-אַנערקענונג.
- מאָמענטן-מעטאָד פֿאַר דינע דראָטן: פֿולן די אימפּעדאַנץ-מאַטריץ און אַ לינעאַרער לייזער.
- אײַנגאַנג-אימפּעדאַנץ פֿון אַ האַלב-כוואַליע דיפּאָל, אָפּגעפּרוּווט קעגן פּובליקירטע ווערטן.
- שטראַלונג-מוסטער (RP קאַרטע), געווינס אין dBi, און אַ פּערפֿעקטע ערד לויט דער שפּיגל-בילד-מעטאָד.
- NEC-2-סטיל טעקסט-באַריכט פּלוס JSON, און אַ WebAssembly בויונג מיט אַ קאַנוואַס-ווײַזער פֿאַר גיאָמעטריע און 2D מוסטערס.

קיין איינס פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## בויען און טעסטירן

```bash
cargo test --workspace
cargo run -p antena-cli -- dipole 14.2
```

## מיטארבעטן

לייענט `CONTRIBUTING.md`, קלויבט אויס אַן אויפֿגאַבע מיט דער עטיקעט `good first issue` פֿון `docs/issues/` און עפֿנט אַ pull request. קיין בייטראָג איז נישט צו קליין: אַ טאַבעלע-שורה, אַ טעסט אָדער אַן איבערזעצונג צייל טאַקע.

## אומאָפּהענגיקע אימפּלעמענטאַציע

געשריבן לויט עפֿנטלעכע ספּעציפֿיקאַציעס און לערנביכער; קיין קוואַל-קאָד פֿון דריטע זײַטן ווערט נישט קאָפּירט (זעט `CLEANROOM.md`).

## דערלויבעניש

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## שטיצע

טרייד-פֿרײַ (trade-free): קיין נאָכשפּירן, קיין רעקלאַמע. אויב עס איז נוציק, קענט איר שטיצן דעם מחבר: https://buymeacoffee.com/echo.of.the.strings
