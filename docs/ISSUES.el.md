# ANTENA — οι πρώτες δέκα εργασίες

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · **Ελληνικά** · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Δημιουργήστε τες στο GitHub με `scripts/create-issues.sh OWNER/REPO`. Σχολιάστε σε ένα issue για να το διεκδικήσετε.

1. **Ανάλυση των υπόλοιπων καρτών: CM, CE, GE, EX, FR, RP, EN** — `good first issue`, `area:parser`
   Μία συνάρτηση ανά κάρτα, με το ίδιο στυλ με το `parse_gw`· δοκιμές για σωστές και κακοσχηματισμένες κάρτες· ένας τύπος `Deck` που κρατά όλες τις κάρτες με τη σειρά.

2. **Επικύρωση γεωμετρίας: μήκος τμήματος, ακτίνα, τομές καλωδίων** — `good first issue`, `area:geometry`
   Προειδοποίηση όταν ένα τμήμα υπερβαίνει το λ/10 ή η ακτίνα > τμήμα/8 (αναφέρετε την πηγή του κανόνα). Επιστρέφετε προειδοποιήσεις, ποτέ panic.

3. **Συμπλήρωση πίνακα εμπέδησης ελεύθερου χώρου (βάση παλμού, πυρήνας λεπτού σύρματος)** — `help wanted`, `area:solver`
   Τεκμηριώστε τη διατύπωση με αναφορές εξισώσεων· δοκιμάστε μονάδα για τη συμμετρία και μια περίπτωση δύο τμημάτων με το χέρι.

4. **Γραμμική επίλυση (δική μας LU με μερική οδήγηση ή ένα crate με ελεύθερη άδεια)** — `help wanted`, `area:solver`
   Μιγαδικοί πίνακες· προστασία αριθμού κατάστασης· δοκιμή απέναντι σε γνωστό μιγαδικό σύστημα 3×3.

5. **Εμπέδηση εισόδου διπόλου μισού κύματος: επικύρωση με δημοσιευμένες τιμές** — `help wanted`, `tests`, `area:solver`
   Λεπτό δίπολο, 21 τμήματα: πραγματικό μέρος ≈ 73 Ω ± ανοχή που δηλώνεται και αιτιολογείται· αναφέρετε την πηγή.

6. **Διάγραμμα ακτινοβολίας (κάρτα RP): μακρινό πεδίο, κέρδος σε dBi** — `help wanted`, `area:solver`
   Σάρωση αζιμουθίου/ανύψωσης· συγκρίνετε το σχήμα του διαγράμματος του διπόλου με το αναλυτικό.

7. **Τέλεια γείωση με τη μέθοδο των ειδώλων** — `help wanted`, `area:ground`
   Κατακόρυφο μονόπολο πάνω από τέλεια γείωση ≈ 36 Ω· η γείωση Sommerfeld/Norton σε μεταγενέστερο issue.

8. **Έξοδος: αναφορά κειμένου τύπου NEC-2 και JSON** — `good first issue`, `area:output`
   Σταθερό σχήμα JSON στο `docs/`· δοκιμές golden-file.

9. **Έκδοση WebAssembly και πρόγραμμα προβολής canvas για γεωμετρία και δισδιάστατα διαγράμματα** — `help wanted`, `area:wasm`
   Στατική σελίδα στο `docs/demo/`· επικολλήστε ένα deck, δείτε τα καλώδια και το διάγραμμα.

10. **Επικοινωνία με το Open Research Institute για το Arcanum: κοινά μοντέλα δοκιμών και άδειες** — `help wanted`, `docs`
   Ανοίξτε συζήτηση upstream, συνοψίστε το αποτέλεσμα στο `docs/COORDINATION.md` (τι μοιράζεται, τι μένει ξεχωριστό).
