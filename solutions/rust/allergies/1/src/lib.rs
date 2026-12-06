use std::collections::HashMap;

pub struct Allergies {
    score: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Allergen {
    Eggs,
    Peanuts,
    Shellfish,
    Strawberries,
    Tomatoes,
    Chocolate,
    Pollen,
    Cats,
}

impl Allergies {
    pub fn new(score: u32) -> Self {
        Allergies { score }
    }

    pub fn is_allergic_to(mut self, allergen: &Allergen) -> bool {
        self.allergies().contains(allergen)
    }

    pub fn allergies(&mut self) -> Vec<Allergen> {
        let score_allergen_map: HashMap<u32, Allergen> = HashMap::from([
            (1, Allergen::Eggs),
            (2, Allergen::Peanuts),
            (4, Allergen::Shellfish),
            (8, Allergen::Strawberries),
            (16, Allergen::Tomatoes),
            (32, Allergen::Chocolate),
            (64, Allergen::Pollen),
            (128, Allergen::Cats),
        ]);

        let scores: [u32; 8] = [128, 64, 32, 16, 8, 4, 2, 1];

        if self.score == 0 {
            return vec![];
        }

        let mut allergens: Vec<Allergen> = Vec::new();

        if self.score > 256 {
            self.score -= 256;
        }

        println!("Score after sub: {}", self.score);

        scores.iter().for_each(|score| {
            println!("Outside - {} >= {}", self.score, score);
            if self.score >= *score {
                print!("{} >= {}", self.score, score);
                let allergen = score_allergen_map.get(score).expect("Key not found");
                allergens.push(*allergen);
                self.score -= score;
                println!(" ; {}", self.score);
            }
        });

        allergens.reverse();

        allergens
    }
}
