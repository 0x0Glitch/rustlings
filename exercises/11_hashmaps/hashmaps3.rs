use std::collections::HashMap;

// A structure to store the goal details of a team.
#[derive(Default)]
struct TeamScores {
    goals_scored: u8,
    goals_conceded: u8,
}

fn build_scores_table<'a>(results: &'a str) -> HashMap<&'a str, TeamScores> {
    let mut scores: HashMap<&'a str, TeamScores> = HashMap::new();

    for line in results.lines() {
        let mut it = line.split(',');

        let team_1_name = it.next().unwrap();
        let team_2_name = it.next().unwrap();
        let team_1_score: u8 = it.next().unwrap().parse().unwrap();
        let team_2_score: u8 = it.next().unwrap().parse().unwrap();

        // Update team 1
        {
            let entry = scores.entry(team_1_name).or_default();
            entry.goals_scored = entry.goals_scored.wrapping_add(team_1_score);
            entry.goals_conceded = entry.goals_conceded.wrapping_add(team_2_score);
        }

        // Update team 2
        {
            let entry = scores.entry(team_2_name).or_default();
            entry.goals_scored = entry.goals_scored.wrapping_add(team_2_score);
            entry.goals_conceded = entry.goals_conceded.wrapping_add(team_1_score);
        }
    }

    scores
}


fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESULTS: &str = "England,France,4,2
France,Italy,3,1
Poland,Spain,2,0
Germany,England,2,1
England,Spain,1,0";

    #[test]
    fn build_scores() {
        let scores = build_scores_table(RESULTS);

        assert!(["England", "France", "Germany", "Italy", "Poland", "Spain"]
            .into_iter()
            .all(|team_name| scores.contains_key(team_name)));
    }

    #[test]
    fn validate_team_score_1() {
        let scores = build_scores_table(RESULTS);
        let team = scores.get("England").unwrap();
        assert_eq!(team.goals_scored, 6);
        assert_eq!(team.goals_conceded, 4);
    }

    #[test]
    fn validate_team_score_2() {
        let scores = build_scores_table(RESULTS);
        let team = scores.get("Spain").unwrap();
        assert_eq!(team.goals_scored, 0);
        assert_eq!(team.goals_conceded, 3);
    }
}
