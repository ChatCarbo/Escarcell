//! Lecture minimale de JSON (RFC 8259), sans dépendance : objets, tableaux, chaînes, nombres, booléens, null.
//! Les nombres sont gardés sous forme de texte, pour être convertis exactement en entiers (jamais de passage
//! par un nombre à virgule pour un montant).

#[derive(Clone, Debug, PartialEq)]
pub enum Valeur {
    Nul,
    Booleen(bool),
    /// Texte du nombre, tel qu'écrit (« 6.65379E8 »).
    Nombre(String),
    Texte(String),
    Tableau(Vec<Valeur>),
    Objet(Vec<(String, Valeur)>),
}

impl Valeur {
    pub fn champ(&self, cle: &str) -> Option<&Valeur> {
        match self {
            Valeur::Objet(c) => c.iter().find(|(k, _)| k == cle).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn tableau(&self) -> Option<&[Valeur]> {
        match self {
            Valeur::Tableau(t) => Some(t),
            _ => None,
        }
    }

    pub fn texte(&self) -> Option<&str> {
        match self {
            Valeur::Texte(t) => Some(t),
            _ => None,
        }
    }

    /// Nombre arrondi à l'entier le plus proche (demi vers l'extérieur), calculé exactement.
    pub fn entier(&self) -> Option<i64> {
        match self {
            Valeur::Nombre(t) => entier_exact(t, 0),
            _ => None,
        }
    }

    /// Nombre × 10^`decimales`, arrondi à l'entier le plus proche.
    pub fn entier_echelle(&self, decimales: u32) -> Option<i64> {
        match self {
            Valeur::Nombre(t) => entier_exact(t, decimales as i32),
            _ => None,
        }
    }
}

/// Convertit le texte d'un nombre JSON en entier × 10^`decalage`, exactement (mantisse et exposant entiers).
fn entier_exact(t: &str, decalage: i32) -> Option<i64> {
    let (negatif, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t),
    };
    let (mantisse, exposant) = match t.find(['e', 'E']) {
        Some(i) => (&t[..i], t[i + 1..].parse::<i32>().ok()?),
        None => (t, 0),
    };
    let (entiere, fraction) = mantisse.split_once('.').unwrap_or((mantisse, ""));
    if entiere.is_empty() || !entiere.chars().chain(fraction.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let chiffres: String = format!("{entiere}{fraction}");
    let chiffres = chiffres.trim_start_matches('0');
    let puissance = exposant.checked_add(decalage)?.checked_sub(fraction.len() as i32)?;
    if chiffres.is_empty() {
        return Some(0);
    }
    if chiffres.len() > 36 {
        return None;
    }
    let n: i128 = chiffres.parse().ok()?;
    let v: i128 = if puissance >= 0 {
        n.checked_mul(10i128.checked_pow(puissance as u32)?)?
    } else {
        let d = 10i128.checked_pow((-puissance) as u32).unwrap_or(i128::MAX);
        (n + d / 2) / d
    };
    let v = i64::try_from(v).ok()?;
    Some(if negatif { -v } else { v })
}

struct Lecteur<'a> {
    b: &'a [u8],
    i: usize,
    profondeur: usize,
}

const PROFONDEUR_MAX: usize = 64;

impl Lecteur<'_> {
    fn espaces(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn erreur<T>(&self, m: &str) -> Result<T, String> {
        Err(format!("JSON invalide (position {}) : {m}", self.i))
    }

    fn valeur(&mut self) -> Result<Valeur, String> {
        self.espaces();
        match self.b.get(self.i) {
            Some(b'{') => self.objet(),
            Some(b'[') => self.tableau(),
            Some(b'"') => Ok(Valeur::Texte(self.chaine()?)),
            Some(b't') => self.mot("true", Valeur::Booleen(true)),
            Some(b'f') => self.mot("false", Valeur::Booleen(false)),
            Some(b'n') => self.mot("null", Valeur::Nul),
            Some(c) if *c == b'-' || c.is_ascii_digit() => self.nombre(),
            _ => self.erreur("valeur attendue"),
        }
    }

    fn mot(&mut self, m: &str, v: Valeur) -> Result<Valeur, String> {
        if self.b[self.i..].starts_with(m.as_bytes()) {
            self.i += m.len();
            Ok(v)
        } else {
            self.erreur("mot inconnu")
        }
    }

    fn nombre(&mut self) -> Result<Valeur, String> {
        let debut = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.b[debut..self.i]).map_err(|e| e.to_string())?;
        if t.parse::<f64>().is_err() {
            return self.erreur("nombre invalide");
        }
        Ok(Valeur::Nombre(t.to_string()))
    }

    fn chaine(&mut self) -> Result<String, String> {
        self.i += 1; // guillemet ouvrant
        let mut s: Vec<u8> = Vec::new();
        loop {
            match self.b.get(self.i) {
                None => return self.erreur("chaîne non terminée"),
                Some(b'"') => {
                    self.i += 1;
                    return String::from_utf8(s).map_err(|e| e.to_string());
                }
                Some(b'\\') => {
                    let c = *self.b.get(self.i + 1).ok_or("JSON invalide : échappement")?;
                    self.i += 2;
                    let r = match c {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let h = self.b.get(self.i..self.i + 4).ok_or("JSON invalide : \\u")?;
                            let code = u32::from_str_radix(std::str::from_utf8(h).map_err(|e| e.to_string())?, 16)
                                .map_err(|e| e.to_string())?;
                            self.i += 4;
                            char::from_u32(code).unwrap_or('\u{fffd}')
                        }
                        _ => return self.erreur("échappement inconnu"),
                    };
                    let mut tampon = [0u8; 4];
                    s.extend_from_slice(r.encode_utf8(&mut tampon).as_bytes());
                }
                Some(&c) => {
                    s.push(c);
                    self.i += 1;
                }
            }
        }
    }

    fn entrer(&mut self) -> Result<(), String> {
        self.profondeur += 1;
        if self.profondeur > PROFONDEUR_MAX {
            return self.erreur("imbrication trop profonde");
        }
        self.i += 1;
        Ok(())
    }

    fn tableau(&mut self) -> Result<Valeur, String> {
        self.entrer()?;
        let mut v = Vec::new();
        self.espaces();
        if self.b.get(self.i) == Some(&b']') {
            self.i += 1;
            self.profondeur -= 1;
            return Ok(Valeur::Tableau(v));
        }
        loop {
            v.push(self.valeur()?);
            self.espaces();
            match self.b.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    self.profondeur -= 1;
                    return Ok(Valeur::Tableau(v));
                }
                _ => return self.erreur("« , » ou « ] » attendu"),
            }
        }
    }

    fn objet(&mut self) -> Result<Valeur, String> {
        self.entrer()?;
        let mut v = Vec::new();
        self.espaces();
        if self.b.get(self.i) == Some(&b'}') {
            self.i += 1;
            self.profondeur -= 1;
            return Ok(Valeur::Objet(v));
        }
        loop {
            self.espaces();
            if self.b.get(self.i) != Some(&b'"') {
                return self.erreur("clé attendue");
            }
            let k = self.chaine()?;
            self.espaces();
            if self.b.get(self.i) != Some(&b':') {
                return self.erreur("« : » attendu");
            }
            self.i += 1;
            v.push((k, self.valeur()?));
            self.espaces();
            match self.b.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    self.profondeur -= 1;
                    return Ok(Valeur::Objet(v));
                }
                _ => return self.erreur("« , » ou « } » attendu"),
            }
        }
    }
}

/// Lit un document JSON complet.
pub fn lire(texte: &str) -> Result<Valeur, String> {
    let mut l = Lecteur { b: texte.as_bytes(), i: 0, profondeur: 0 };
    let v = l.valeur()?;
    l.espaces();
    if l.i != l.b.len() {
        return l.erreur("texte après la fin du document");
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture() {
        let v = lire(r#" {"a": [1, -2.5e1, null, true], "b": {"c": "é\"é\n"}, "d": []} "#).unwrap();
        let a = v.champ("a").unwrap().tableau().unwrap();
        assert_eq!(a[0].entier(), Some(1));
        assert_eq!(a[1].entier(), Some(-25));
        assert_eq!(a[2], Valeur::Nul);
        assert_eq!(a[3], Valeur::Booleen(true));
        assert_eq!(v.champ("b").unwrap().champ("c").unwrap().texte(), Some("é\"é\n"));
        assert_eq!(v.champ("d").unwrap().tableau().unwrap().len(), 0);
        assert!(v.champ("z").is_none());
    }

    #[test]
    fn nombres_exacts() {
        let n = |t: &str| Valeur::Nombre(t.into());
        assert_eq!(n("6.65379E8").entier(), Some(665_379_000));
        assert_eq!(n("4.4243E7").entier(), Some(44_243_000));
        assert_eq!(n("2.45E7").entier(), Some(24_500_000));
        assert_eq!(n("-1.5").entier(), Some(-2)); // demi vers l'extérieur
        assert_eq!(n("0.000").entier(), Some(0));
        assert_eq!(n("1.2").entier_echelle(6), Some(1_200_000));
        assert_eq!(n("0.0012").entier_echelle(6), Some(1_200));
        assert_eq!(n("1E30").entier(), None); // hors limites
        assert_eq!(Valeur::Texte("1".into()).entier(), None);
    }

    #[test]
    fn documents_invalides() {
        for t in ["", "{", "[1,]", "{\"a\" 1}", "{\"a\":1} x", "\"abc", "[1.2.3]", "nul"] {
            assert!(lire(t).is_err(), "{t}");
        }
        let profond = "[".repeat(100) + &"]".repeat(100);
        assert!(lire(&profond).is_err());
    }
}
