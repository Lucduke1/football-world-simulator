//! Clubs européens fictifs (V0.10) et noms de joueurs par pays. Tout est généré et marqué comme tel :
//! aucun club réel n'est repris et aucun nom de club n'existe deux fois dans la base.

use crate::generate;
use crate::model::*;
use crate::world::World;
use fws_rng::{Stream, WorldSeed};

/// (code pays, pays, langue des noms, club, ville, stade)
pub const CLUBS: [(&str, &str, &str, &str, &str, &str); 52] = [
    ("AUT", "Autriche", "de", "SK Donau Adler", "Vienne", "Donaupark Arena"), ("AUT", "Autriche", "de", "FC Alpenstern Innsbruck", "Innsbruck", "Nordkette-Stadion"),
    ("SUI", "Suisse", "de", "FC Limmat Löwen", "Zurich", "Limmatstadion"), ("SUI", "Suisse", "fr", "Léman Olympique", "Lausanne", "Stade des Rives"),
    ("SCO", "Écosse", "en", "Clydebank Rovers United", "Glasgow", "Broomfield Park"), ("SCO", "Écosse", "en", "Leith Harbour FC", "Édimbourg", "Harbour Road"),
    ("DEN", "Danemark", "sc", "Øresund Boldklub", "Copenhague", "Sundby Arena"), ("DEN", "Danemark", "sc", "Limfjord IF", "Aalborg", "Limfjord Park"),
    ("NOR", "Norvège", "sc", "Fjordkraft Bergen IL", "Bergen", "Fjord Arena"), ("NOR", "Norvège", "sc", "Nordlys Tromsø FK", "Tromsø", "Nordlys Stadion"),
    ("SWE", "Suède", "sc", "Mälaren IF", "Stockholm", "Mälarvallen"), ("SWE", "Suède", "sc", "Göta Kanal BK", "Göteborg", "Kanalvallen"),
    ("POL", "Pologne", "pl", "Biały Orzeł Warszawa", "Varsovie", "Stadion Orła"), ("POL", "Pologne", "pl", "Bałtyk Portowiec", "Gdańsk", "Stadion Portowy"),
    ("CZE", "République tchèque", "cz", "FK Vltava Praha", "Prague", "Vltava Aréna"), ("CZE", "République tchèque", "cz", "SK Moravský Lev", "Brno", "Lví Aréna"),
    ("CRO", "Croatie", "yu", "NK Jadranski Val", "Split", "Stadion Marina"), ("CRO", "Croatie", "yu", "HNK Medvednica", "Zagreb", "Stadion Sljeme"),
    ("SRB", "Serbie", "yu", "FK Beli Dunav", "Belgrade", "Stadion Dunav"), ("SRB", "Serbie", "yu", "FK Šumadija Lavovi", "Kragujevac", "Stadion Šumadija"),
    ("GRE", "Grèce", "gr", "AO Aigaion", "Le Pirée", "Aigaion Arena"), ("GRE", "Grèce", "gr", "Makedonikos Aetos", "Thessalonique", "Stadio Aetos"),
    ("UKR", "Ukraine", "uk", "FK Dnipro Sokil", "Dnipro", "Sokil Arena"), ("UKR", "Ukraine", "uk", "Karpatska Zirka", "Lviv", "Stadion Zirka"),
    ("ROU", "Roumanie", "ro", "AS Carpații Brașov", "Brașov", "Arena Carpați"), ("ROU", "Roumanie", "ro", "Marea Neagră Constanța", "Constanța", "Stadionul Farul Vechi"),
    ("HUN", "Hongrie", "hu", "Duna Sólyom SE", "Budapest", "Sólyom Aréna"), ("HUN", "Hongrie", "hu", "Tisza Szegedi AK", "Szeged", "Tisza Stadion"),
    ("BUL", "Bulgarie", "bg", "FK Vitosha Orli", "Sofia", "Vitosha Arena"), ("BUL", "Bulgarie", "bg", "Cherno More Delfini", "Varna", "Delfin Stadion"),
    ("SVK", "Slovaquie", "cz", "FK Tatranskí Rysi", "Poprad", "Tatry Aréna"), ("SVK", "Slovaquie", "cz", "Dunajská Hviezda", "Bratislava", "Hviezda Aréna"),
    ("SVN", "Slovénie", "yu", "NK Triglav Zmaji", "Ljubljana", "Zmajev Stadion"), ("SVN", "Slovénie", "yu", "NK Drava Sokoli", "Maribor", "Dravski Park"),
    ("IRL", "Irlande", "en", "Liffey Celts FC", "Dublin", "Liffeyside Park"), ("IRL", "Irlande", "en", "Cork Harbour Athletic", "Cork", "Leeside Ground"),
    ("FIN", "Finlande", "fi", "Itämeri PS", "Helsinki", "Itämeri Areena"), ("FIN", "Finlande", "fi", "Pohjan Karhut", "Oulu", "Karhupuisto"),
    ("ISL", "Islande", "is", "Eldfjall Reykjavík", "Reykjavik", "Eldfjallavöllur"), ("ISL", "Islande", "is", "Norðurljós Akureyri", "Akureyri", "Norðurvöllur"),
    ("CYP", "Chypre", "gr", "Kypriakos Asteras", "Nicosie", "Asteras Park"), ("CYP", "Chypre", "gr", "Thalassa Limassol", "Limassol", "Thalassa Stadium"),
    ("BIH", "Bosnie-Herzégovine", "yu", "FK Bosanski Vuk", "Sarajevo", "Stadion Vuk"), ("BIH", "Bosnie-Herzégovine", "yu", "Neretva Mostar", "Mostar", "Stadion Neretva"),
    ("ALB", "Albanie", "al", "KF Shqiponja Tirana", "Tirana", "Arena Shqiponja"), ("ALB", "Albanie", "al", "KF Adriatiku Durrës", "Durrës", "Stadiumi Adriatik"),
    ("WAL", "Pays de Galles", "en", "Red Valley Cardiff", "Cardiff", "Valley Park"), ("WAL", "Pays de Galles", "en", "Snowdonia Dragons", "Bangor", "Dragon Field"),
    ("GEO", "Géorgie", "ge", "FC Kavkasioni", "Tbilissi", "Kavkasioni Arena"), ("GEO", "Géorgie", "ge", "Kolkheti Batumi 1923", "Batoumi", "Kolkheti Arena"),
    ("LTU", "Lituanie", "lt", "FK Baltijos Vilkai", "Vilnius", "Vilkų Arena"), ("LTU", "Lituanie", "lt", "Nemunas Kaunas SK", "Kaunas", "Nemuno Stadionas"),
];

fn pools(lang: &str) -> (&'static str, &'static str) {
    match lang {
        "de" => ("Lukas Jonas Felix Maximilian Niklas Florian Tobias Moritz Leon David Julian Fabian Simon Jannik Marcel Dominik", "Gruber Huber Steiner Bauer Wagner Berger Fuchs Keller Brunner Hofer Lehner Schuster Winkler Egger Vogt Krämer Lang Seidl"),
        "fr" => ("Loïc Mathieu Kevin Bastien Yann Théo Maxime Alexis Romain Nicolas Jordan Dylan Quentin Steven", "Favre Rochat Blanc Monnier Girard Chappuis Morel Perrin Dubois Renaud Marchand Colin Besson Jacquet Roux Lambert"),
        "en" => ("Callum Ryan Liam Jack Scott Connor Aaron Owen Rhys Sean Declan Kieran Lewis Jamie Ross Nathan", "Murray Walsh Doyle Fraser Campbell Hughes Griffiths Byrne Stewart Kerr Morgan Nolan Lennox Pryce Burke Reid Sinclair Quinn"),
        "sc" => ("Emil Magnus Oliver Sander Kristian Mads Rasmus Viktor Anton Jakob Mikkel Henrik Sebastian Elias Lars Axel", "Lund Berg Dahl Nyström Holm Lindqvist Krogh Sørensen Haugen Eriksen Bakke Sandberg Vestergaard Ström Nygaard Hedlund"),
        "pl" => ("Jakub Kacper Mateusz Piotr Bartosz Michał Szymon Kamil Tomasz Paweł Adrian Dawid Patryk Filip", "Nowicki Zieliński Kowalczyk Wójcik Mazur Kaczmarek Piątkowski Sikora Bąk Górski Jankowski Wrona Pawlak Lis Rutkowski"),
        "cz" => ("Tomáš Jan Petr Ondřej Lukáš Martin Marek Jakub Michal Vojtěch Adam Filip Matěj Daniel", "Novotný Dvořák Hruška Kučera Beneš Kolář Urban Sedlák Vaněk Hložek Zeman Bartoš Krejčí Fiala Šimek"),
        "yu" => ("Luka Marko Ivan Nikola Petar Stefan Filip Mateo Dario Josip Milan Ante Amar Jure Matija Vedran", "Kovač Marić Babić Jurić Petrović Vuković Horvat Ilić Knežević Pavlović Zupan Hadžić Radić Stojanović Perić Božić Kranjc"),
        "gr" => ("Giorgos Dimitris Kostas Nikos Panagiotis Christos Vasilis Andreas Stelios Thanasis Marios Petros Alexandros Fotis", "Papadakis Nikolaou Georgiou Karras Ioannidis Makris Vlachos Christodoulou Pappas Zacharis Mavros Lazaridis Samaras Kyriakou"),
        "uk" => ("Andriy Oleksandr Dmytro Serhiy Viktor Mykola Taras Bohdan Artem Yuriy Roman Denys Ivan Vitaliy", "Kovalenko Bondarenko Shevchuk Tkachenko Melnyk Kravets Marchenko Lysenko Rudenko Savchenko Moroz Boyko Hrytsenko Petrenko"),
        "ro" => ("Andrei Alexandru Mihai Ionuț Răzvan Cristian Florin Denis Vlad Bogdan Marius Radu Ștefan Darius", "Popescu Ionescu Dumitru Stan Munteanu Rusu Moldovan Marin Toma Ciobanu Dobre Lazăr Neagu Barbu"),
        "hu" => ("Bence Ádám Dániel Balázs Máté Gergő László Zoltán Dominik Roland Attila Krisztián Márk Barnabás", "Nagy Kovács Tóth Szabó Horváth Varga Kiss Molnár Németh Farkas Balogh Papp Lakatos Juhász"),
        "bg" => ("Georgi Ivan Kiril Dimitar Nikolay Todor Martin Stanislav Petar Plamen Aleksandar Hristo Boris Svetoslav", "Ivanov Dimitrov Petkov Stoyanov Kolev Angelov Vasilev Todorov Marinov Iliev Yordanov Nedelev Popov Gospodinov"),
        "fi" => ("Eetu Joona Mikko Teemu Lauri Jere Aleksi Santeri Onni Ville Juho Oskari Rasmus Valtteri", "Virtanen Korhonen Nieminen Mäkelä Laine Heikkinen Koskinen Järvinen Lehtonen Salonen Rantala Hakala"),
        "is" => ("Aron Birkir Jón Gylfi Kári Hörður Arnór Sverrir Ísak Hákon Viðar Rúnar", "Sigurðsson Jónsson Gunnarsson Magnússon Ólafsson Einarsson Þórsson Kristjánsson Björnsson Helgason Stefánsson"),
        "al" => ("Ardit Elseid Klaus Endri Kristi Ermir Arlind Armando Enis Mërgim Taulant Keidi", "Hoxha Shehu Gjoka Leka Dervishi Prifti Meta Kola Basha Çela Marku Lushi"),
        "ge" => ("Giorgi Luka Saba Nika Otar Levan Zurab Irakli Davit Tornike Guram Beka", "Kvelashvili Beridze Gelashvili Maisuradze Lomidze Kapanadze Tsiklauri Giorgadze Chkheidze Dvali Mamardashvili-Liani Abashidze"),
        "lt" => ("Lukas Tomas Mantas Paulius Rokas Domantas Justas Karolis Edvinas Vykintas Arvydas Deividas", "Kazlauskas Petrauskas Jankauskas Stankevičius Butkus Žukauskas Paulauskas Urbonas Kavaliauskas Navickas Ramanauskas"),
        "it" => ("Lorenzo Matteo Alessandro Federico Davide Andrea Simone Riccardo Nicolò Gabriele Marco Filippo", "Bianchi Ricci Marini Conti Galli Ferrara Leone Martini Greco Rinaldi Caruso Villa Serra Moretti"),
        "es" => ("Santiago Mateo Diego Sebastián Matías Nicolás Facundo Juan Andrés Luis Carlos Emiliano Gonzalo Cristian Rodrigo Julián", "Rojas Vargas Cabrera Benítez Quintero Salazar Paredes Medina Ortega Acosta Figueroa Ibarra Cáceres Montoya Navarro Peralta Valencia"),
        "pt" => ("Gabriel Lucas Matheus Rafael Bruno Thiago Vinícius João Pedro Caio Felipe Renan Igor Wesley Danilo Diogo", "Almeida Barbosa Ribeiro Moreira Cardoso Teixeira Nogueira Freitas Batista Araújo Monteiro Rocha Lopes Tavares Pinto"),
        "nl" => ("Daan Sem Jesse Thijs Bram Lars Ruben Sven Joost Niels Stijn Luuk", "Vermeer Bakker Visser Dekker Mulder Bosman Kuipers Peeters Jansen Hendriks Smit Maes"),
        "tr" => ("Emre Burak Kerem Yusuf Ozan Cenk Mert Hakan Arda Oğuz Kaan Umut", "Yılmaz Demir Kaya Şahin Aydın Arslan Doğan Kılıç Çetin Polat Aksoy Erdem"),
        "ar" => ("Youssef Ahmed Karim Mohamed Amine Hamza Omar Khaled Mahmoud Tarek Walid Sofiane Bilal Hassan", "Benali Haddad Mansouri Trabelsi Hassan Saïd Cherif Bouzid Zidan Rahmani Amrani Khalil Ferjani Saleh"),
        "af" => ("Moussa Ibrahim Cheikh Mamadou Emmanuel Samuel Kofi Abdoulaye Ousmane Junior Serge Franck Daniel Chidi Eric Patrick", "Diallo Traoré Koné Mensah Okafor Ndiaye Camara Ouattara Mbemba Asante Eze Sissoko Diarra Kamara Nkoulou Boateng Zulu Dlamini"),
        "jp" => ("Haruto Yuto Sota Ren Kaito Takumi Daichi Shun Hiroki Riku Kenta Ryota", "Tanaka Suzuki Takahashi Watanabe Ito Yamamoto Nakamura Kobayashi Kato Yoshida Sasaki Mori"),
        "kr" => ("Min-jae Ji-hoon Seung-ho Hyun-woo Jun-ho Tae-yang Dong-hyun Woo-jin Jae-sung Sang-min", "Kim Lee Park Choi Jung Kang Cho Yoon Jang Lim Han Shin"),
        "ir" => ("Ali Mehdi Reza Saeid Milad Amir Hossein Ehsan Omid Farhad Jasur Eldor", "Rezaei Karimi Hosseini Moradi Ahmadi Jafari Rahimi Azizov Shomurod Khani Nouri Sadeghi"),
        _ => ("Alex Tom Nico Leo Max Ben Sam Dan", "Martin Simon Thomas Robert Adam Daniel Vincent Laurent"),
    }
}

pub fn person(s: &mut Stream, lang: &str) -> String {
    let (f, l) = pools(lang);
    let (f, l): (Vec<&str>, Vec<&str>) = (f.split(' ').collect(), l.split(' ').collect());
    format!("{} {}", f[s.below(f.len() as u64) as usize], l[s.below(l.len() as u64) as usize])
}

/// Effectif cible équilibré d'un club : 25 joueurs, deux avant-centres seulement, de vrais ailiers, des milieux défensifs et des meneurs.
pub const BALANCED: [Pos; 25] = {
    use Pos::*;
    [G, G, G, DC, DC, DC, DC, DD, DD, DG, DG, MDC, MDC, MDC, MC, MC, MC, MOC, MOC, AD, AD, AG, AG, BU, BU]
};

/// Coquille de club (tout est généré).
pub fn shell(uid: String, name: String, country: &str, city: &str, stadium: String, capacity: u32, reputation: u8, kind: u8) -> Club {
    Club {
        uid, name, division: String::new(), group: String::new(), city: city.into(), stadium, capacity, colors: String::new(), reputation,
        balance: 0, controlled: false, coach: Coach { name: String::new(), quality: reputation, provenance: Provenance::Generated },
        provenance: Provenance::Generated, points_penalty: 0, transfer_ban_until: 0, formation: default_formation(), licence: true,
        country: country.into(), gen_range: None, academy: 50, lineups: vec![], active_lineup: 0,
        kind, philosophy: String::new(), tactics: vec![], debts: vec![], honours: vec![],
    }
}

impl World {
    /// Ajoute les clubs fictifs absents de la base (sans doublon d'identifiant ni de nom). Renvoie le nombre ajouté.
    pub fn add_fictional_clubs(&mut self) -> usize {
        let norm = fws_rules::pyramid::normalize;
        let mut names: std::collections::BTreeSet<String> = self.clubs.iter().map(|c| norm(&c.name)).collect();
        let uids: std::collections::BTreeSet<String> = self.clubs.iter().map(|c| c.uid.clone()).collect();
        let mut added = 0;
        for (i, (iso, country, lang, name, city, stadium)) in CLUBS.iter().enumerate() {
            let uid = format!("EUF-{iso}-{}", i % 2 + 1);
            if uids.contains(&uid) || !names.insert(norm(name)) {
                continue;
            }
            let mut s = WorldSeed(self.seed).stream(&format!("foreign/{uid}"));
            // GEN volontairement modeste : sous les grands clubs de Miréva, mais compétitif en Conférence League.
            let lo = 59 + s.below(7) as u8 + if i % 2 == 0 { 2 } else { 0 };
            let hi = lo + 11;
            let mut c = shell(uid.clone(), (*name).into(), iso, city, (*stadium).into(), 9_000 + 500 * s.below(48) as u32, lo + 4, 0);
            c.gen_range = Some((lo, hi));
            c.coach = Coach { name: person(&mut s, lang), quality: lo + 2, provenance: Provenance::Generated };
            c.balance = (4 + s.below(22) as i64 + (lo as i64 - 58) * 2) * 1_000_000_00;
            let ci = self.clubs.len();
            self.clubs.push(c);
            for (k, pos) in BALANCED.iter().enumerate() {
                let mut p = generate::generated_player(&mut s, format!("{uid}-{k:02}"), *pos, lo as i32, self.season, Some(ci), false);
                p.name = person(&mut s, lang);
                p.nationality = if s.below(10) < 8 { (*country).into() } else { ["Brésil", "Nigeria", "Sénégal", "Argentine", "Serbie", "Croatie"][s.below(6) as usize].into() };
                p.wage = generate::wage_for(p.gen(), 3);
                let p = self.with_profile(p);
                self.players.push(p);
            }
            added += 1;
        }
        added
    }
}
