//! Agent-authored General American normalization regressions.
use nrmlz::normalize_en;

fn expect(cases: &[(&str, &str)]) {
    for (text, reading) in cases {
        assert_eq!(&normalize_en(text), reading, "{text}");
    }
}

#[test]
fn bare_in_is_not_an_explicit_inch_symbol() {
    expect(&[
        (
            "I wake up at 5 in the morning.",
            "I wake up at five in the morning.",
        ),
        (
            "It happened in 1999 in Ohio.",
            "It happened in nineteen ninety-nine in Ohio.",
        ),
        ("Only 1 in 10 passed.", "Only one in ten passed."),
        (
            "Come at 6:30 in the evening.",
            "Come at six thirty in the evening.",
        ),
        (
            "Did you find order number 013687 in our system?",
            "Did you find order number zero one three six eight seven in our system?",
        ),
        (
            "The monitor is 20 in. wide.",
            "The monitor is twenty inches wide.",
        ),
        (
            "The fabric is 24 inches wide.",
            "The fabric is twenty-four inches wide.",
        ),
    ]);
}

#[test]
fn identifier_cues_start_at_word_boundaries() {
    expect(&[
        ("Did 19 people show up?", "Did nineteen people show up?"),
        (
            "We paid 849 dollars for it.",
            "We paid eight hundred forty-nine dollars for it.",
        ),
        (
            "She said 85 percent agreed.",
            "She said eighty-five percent agreed.",
        ),
        (
            "Mute it for the next 47 minutes.",
            "Mute it for the next forty-seven minutes.",
        ),
        ("The call was 10 cents.", "The call was ten cents."),
        ("Call 911.", "Call nine one one."),
        ("The ID was 0019.", "The I D was zero zero one nine."),
    ]);
}

#[test]
fn calendar_years_need_semantic_cues() {
    expect(&[
        (
            "It goes back to 1708.",
            "It goes back to seventeen oh eight.",
        ),
        (
            "The strike of 1987 was long.",
            "The strike of nineteen eighty-seven was long.",
        ),
        (
            "Her 1987 speech was great.",
            "Her nineteen eighty-seven speech was great.",
        ),
        (
            "The receipt is dated 2004.",
            "The receipt is dated two thousand four.",
        ),
        (
            "The tent holds up to 1708 people.",
            "The tent holds up to one thousand seven hundred eight people.",
        ),
        (
            "We printed 1987 copies.",
            "We printed one thousand nine hundred eighty-seven copies.",
        ),
    ]);
}

#[test]
fn contextual_phone_numbers_and_explicit_zeros_keep_digits() {
    expect(&[
        (
            "Nobody could reach 911 last night.",
            "Nobody could reach nine one one last night.",
        ),
        ("Our 911 call failed.", "Our nine one one call failed."),
        (
            "We printed 911 invitations.",
            "We printed nine hundred eleven invitations.",
        ),
        ("Locker 042 is open.", "Locker zero four two is open."),
        (
            "Change the door code from 0653 today.",
            "Change the door code from zero six five three today.",
        ),
        (
            "Flight 0472 is delayed.",
            "Flight zero four seven two is delayed.",
        ),
        (
            "The WiFi password is 0000.",
            "The WiFi password is zero zero zero zero.",
        ),
        (
            "Call 555-0142 now.",
            "Call five five five, zero one four two now.",
        ),
        (
            "The number is 020 7946 0123.",
            "The number is zero two zero, seven nine four six, zero one two three.",
        ),
        (
            "020 7946 0123",
            "zero two zero, seven nine four six, zero one two three",
        ),
    ]);
}

#[test]
fn periods_follow_sentence_context_not_abbreviation_spelling() {
    expect(&[
        (
            "She said, \"It went off at 6:20 a.m.\"",
            "She said, \"It went off at six twenty A M.\"",
        ),
        (
            "Mr. Smith vs. Mr. Jones",
            "Mister Smith versus Mister Jones",
        ),
        (
            "At approx. 5 p.m. we left.",
            "At approximately five P M we left.",
        ),
        ("Bring 6 oz. of cheese.", "Bring six ounces of cheese."),
        ("The pool is 8 ft. deep.", "The pool is eight feet deep."),
        (
            "Use 20 oz. Do not add more.",
            "Use twenty ounces. Do not add more.",
        ),
        (
            "Bring 6 oz. Swiss cheese.",
            "Bring six ounces Swiss cheese.",
        ),
        (
            "At 8:02 a.m. I found a branch.",
            "At eight oh two A M I found a branch.",
        ),
        (
            "Drive 55 m.p.h. here.",
            "Drive fifty-five miles per hour here.",
        ),
        ("No. 5 is my favorite.", "Number five is my favorite."),
        (
            "Lt. Rivera spoke at noon.",
            "Lieutenant Rivera spoke at noon.",
        ),
    ]);
}

#[test]
fn spell_the_ups_initialism_but_not_the_word() {
    expect(&[
        ("UPS delivered the package.", "U P S delivered the package."),
        ("It has ups and downs.", "It has ups and downs."),
    ]);
}

#[test]
fn date_and_number_idioms_keep_their_grammatical_roles() {
    expect(&[
        (
            "The 4th of July is a holiday.",
            "The fourth of July is a holiday.",
        ),
        ("It is due on 03/04.", "It is due on March fourth."),
        ("Add 3/4 cup of flour.", "Add three quarters cup of flour."),
        ("We left at 7.30 p.m.", "We left at seven thirty P M."),
        ("It costs 85p.", "It costs eighty-five pence."),
        (
            "The 1990s and the '90s.",
            "The nineteen nineties and the nineties.",
        ),
        ("She started in her 30s.", "She started in her thirties."),
        ("100s of people came.", "Hundreds of people came."),
    ]);
}

#[test]
fn quantities_addresses_and_versions_keep_their_structure() {
    expect(&[
        (
            "The timer ends at 11:09 p.m.",
            "The timer ends at eleven oh nine P M.",
        ),
        (
            "The pass expires on 2024-02-29.",
            "The pass expires on February twenty-ninth, twenty twenty-four.",
        ),
        (
            "Bring $2.05 to the counter.",
            "Bring two dollars and five cents to the counter.",
        ),
        (
            "The test showed 2.005 percent.",
            "The test showed two point zero zero five percent.",
        ),
        (
            "It holds 3-5 kg of grain.",
            "It holds three to five kilograms of grain.",
        ),
        (
            "Use ¾ L of water.",
            "Use three quarters of a liter of water.",
        ),
        (
            "Please visit https://example.org/help.",
            "Please visit example dot org slash help.",
        ),
        (
            "Write to sam@example.net.",
            "Write to sam at example dot net.",
        ),
        (
            "Use version 3.07.001.",
            "Use version three point zero seven point zero zero one.",
        ),
    ]);
}

#[test]
fn figures_with_words_and_symbols_keep_their_meaning() {
    expect(&[
        (
            "Check seat 23A and exit 12B.",
            "Check seat twenty-three A and exit twelve B.",
        ),
        ("Inspect code 42B.", "Inspect code forty-two B."),
        ("Use a 9V battery.", "Use a nine volt battery."),
        ("The supply delivers 9V.", "The supply delivers nine volts."),
        (
            "Play the 4K video and run a 5K.",
            "Play the four K video and run a five K.",
        ),
        (
            "A 401(k) plan is available.",
            "A four oh one K plan is available.",
        ),
        ("She has a 401k.", "She has a four oh one K."),
        ("Use a 2x4 board.", "Use a two by four board."),
        ("It is 3x faster.", "It is three times faster."),
        ("She got an A+.", "She got an A plus."),
        (
            "An RTX 4090 is installed.",
            "An R T X forty ninety is installed.",
        ),
        ("They are open 24/7.", "They are open twenty-four seven."),
        (
            "She scored 9/10 on the quiz.",
            "She scored nine out of ten on the quiz.",
        ),
        ("9/10 on the quiz", "nine out of ten on the quiz"),
        ("24/7", "twenty-four seven"),
        (
            "The fraction is 24/7.",
            "The fraction is twenty-four sevenths.",
        ),
        ("It costs $5/month.", "It costs five dollars per month."),
        ("Mix at a ratio of 3:1.", "Mix at a ratio of three to one."),
        ("It costs 99¢.", "It costs ninety-nine cents."),
        ("He is 5'10\" tall.", "He is five feet ten inches tall."),
        (
            "Add 1 tbsp and 2 tsp of sugar.",
            "Add one tablespoon and two teaspoons of sugar.",
        ),
    ]);
}
