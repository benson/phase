//! CR 113.7: "target … ability from a[n] <quality> source" restricts the source
//! of the targeted ability, for both the copy and the counter effects. Before
//! this axis existed the qualifier was dropped and any source was legal.
//!
//! Every ability here reaches the stack through a public action or its own
//! trigger event, and every legality claim reads the targets the engine offers
//! when the looking spell or ability is announced (CR 601.2c). Card texts are
//! verbatim from MTGJSON, except that Dissonant Wave omits its reminder text.

use engine::game::combat::AttackTarget;
use engine::game::dungeon::DungeonId;
use engine::game::scenario::{CardBuilder, GameRunner, GameScenario, P0, P1};
use engine::types::ability::{AbilityCost, AbilityTag, Effect, TargetRef};
use engine::types::actions::{AlternativeCastDecision, GameAction};
use engine::types::card_type::CoreType;
use engine::types::game_state::{CastPaymentMode, CombatDamageAssignmentMode, WaitingFor};
use engine::types::identifiers::ObjectId;
use engine::types::mana::{ManaColor, ManaCost, ManaCostShard, ManaPool, ManaType, ManaUnit};
use engine::types::phase::Phase;
use engine::types::player::PlayerId;
use engine::types::zones::Zone;

const P2: PlayerId = PlayerId(2);

const WEAVER_OF_HARMONY: &str = "Other enchantment creatures you control get +1/+1.\n{G}, {T}: Copy target activated or triggered ability you control from an enchantment source. You may choose new targets for the copy. (Mana abilities can't be targeted.)";
const TAWNOS: &str = "Haste\n{U}{R}, {T}: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy. (Mana abilities can't be targeted.)";
const SCIENTIST_SUPREME: &str = "Pay 2 life: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy. Activate only during your turn and only once each turn. (Mana abilities can't be targeted.)";
const ECHO: &str = "Vigilance\n{1}, {T}: Copy target activated or triggered ability you control from a creature source. You may choose new targets for the copy. (Mana abilities can't be targeted.)";
const ABSTRUSE_ARCHAIC: &str = "Vigilance\n{1}, {T}: Copy target activated or triggered ability you control from a colorless source. You may choose new targets for the copy. (Mana abilities can't be targeted.)";
const PEREGRINE_DYNAMO: &str = "Haste\n{1}, {T}: Copy target activated or triggered ability you control from another legendary source that's not a commander. You may choose new targets for the copy. (Mana abilities can't be targeted.)";
const RUST: &str =
    "Counter target activated ability from an artifact source. (Mana abilities can't be targeted.)";
const BROWN_OUPHE: &str = "{1}{G}, {T}: Counter target activated ability from an artifact source. (Mana abilities can't be targeted.)";
const AYESHA_TANAKA: &str = "Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)\n{T}: Counter target activated ability from an artifact source unless that ability's controller pays {W}. (Mana abilities can't be targeted.)";
const DISSONANT_WAVE: &str =
    "Counter target activated or triggered ability from a noncreature source.";
const GREEN_SLIME: &str = "Flash\nWhen this creature enters, counter target activated or triggered ability from an artifact or enchantment source. If a permanent's ability is countered this way, destroy that permanent.\nForetell {G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)";

const PHYREXIAN_ARENA: &str = "At the beginning of your upkeep, you draw a card and lose 1 life.";
const SULFURIC_VORTEX: &str = "At the beginning of each player's upkeep, this enchantment deals 2 damage to that player.\nIf a player would gain life, that player gains no life instead.";
const PRODIGAL_PYROMANCER: &str = "{T}: This creature deals 1 damage to any target.";
const ROD_OF_RUIN: &str = "{3}, {T}: This artifact deals 1 damage to any target.";
const PHYREXIAN_RAGER: &str = "When this creature enters, you draw a card and you lose 1 life.";
const ICHOR_WELLSPRING: &str =
    "When this artifact enters or is put into a graveyard from the battlefield, draw a card.";
const DISENCHANT: &str = "Destroy target artifact or enchantment.";
const BONESPLITTER: &str = "Equipped creature gets +2/+0.\nEquip {1}";
const NEUROK_TRANSMUTER: &str = "{U}: Target creature becomes an artifact in addition to its other types until end of turn.\n{U}: Until end of turn, target artifact creature becomes blue and isn't an artifact.";
const MOGG_FANATIC: &str = "Sacrifice this creature: It deals 1 damage to any target.";
const CLOUDSHIFT: &str = "Exile target creature you control, then return that card to the battlefield under your control.";
const GLASSDUST_HULK: &str = "Whenever another artifact you control enters, this creature gets +1/+1 until end of turn and can't be blocked this turn.\nCycling {W/U} ({W/U}, Discard this card: Draw a card.)";
const DRIFTING_MEADOW: &str =
    "This land enters tapped.\n{T}: Add {W}.\nCycling {2} ({2}, Discard this card: Draw a card.)";
const PENDRELL_DRAKE: &str = "Flying\nCycling {2} ({2}, Discard this card: Draw a card.)";
const ENCROACHING_MYCOSYNTH: &str = "Nonland permanents you control are artifacts in addition to their other types. The same is true for permanent spells you control and nonland permanent cards you own that aren't on the battlefield.";
const TORMODS_CRYPT: &str = "{T}, Sacrifice this artifact: Exile target player's graveyard.";
const WILD_MONGREL: &str = "Discard a card: This creature gets +1/+1 and becomes the color of your choice until end of turn.";
const SANDBAR_MERFOLK: &str = "Cycling {2} ({2}, Discard this card: Draw a card.)";
const SKY_HUSSAR: &str = "Flying\nWhen this creature enters, untap all creatures you control.\nForecast — Tap two untapped white and/or blue creatures you control, Reveal this card from your hand: Draw a card. (Activate only during your upkeep and only once each turn.)";
const SKYSCRIBING: &str = "Each player draws X cards.\nForecast — {2}{U}, Reveal this card from your hand: Each player draws a card. (Activate only during your upkeep and only once each turn.)";
const CHANDRA: &str = "This spell can't be countered.\n[+2]: Each opponent gets an emblem with \"At the beginning of your upkeep, this emblem deals 1 damage to you.\"\n[−3]: Chandra deals 3 damage to each non-Elemental creature.\n[−X]: Chandra deals X damage to target creature or planeswalker. If a permanent dealt damage this way would die this turn, exile it instead.";
const VETERAN_DUNGEONEER: &str = "When this creature enters, venture into the dungeon. (Enter the first room or advance to the next room.)";
const REALITY_RIPPLE: &str = "Target artifact, creature, or land phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)";
const KAMAHL: &str = "Haste (This creature can attack and {T} as soon as it comes under your control.)\n{T}: Kamahl deals 3 damage to any target.";
const KUMANO: &str = "{1}{R}: Kumano deals 1 damage to any target.\nIf a creature dealt damage by Kumano this turn would die, exile it instead.";
const SEEKER_OF_SKYBREAK: &str = "{T}: Untap target creature.";
const SAURON: &str = "When you cast this spell, amass Orcs 5, mill five cards, then return a creature card from your graveyard to the battlefield.\nTrample\nWhenever a commander an opponent controls dies, the Ring tempts you.";
const MIRRORWORKS: &str = "Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a token that's a copy of that artifact.";
const MISHRAS_BAUBLE: &str = "{T}, Sacrifice this artifact: Look at the top card of target player's library. Draw a card at the beginning of the next turn's upkeep.";
const TRANSLUMINANT: &str = "{W}, Sacrifice this creature: Create a 1/1 white Spirit creature token with flying at the beginning of the next end step.";
const MURDER: &str = "Destroy target creature.";
const DREGSCAPE_ZOMBIE: &str = "Unearth {B} ({B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)";
const ASHNODS_HARVESTER: &str = "Whenever this creature attacks, exile target card from a graveyard.\nUnearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)";
const DEATHKNELL_KAMI: &str = "Flying\n{2}: This creature gets +1/+1 until end of turn. Sacrifice it at the beginning of the next end step.\nSoulshift 1 (When this creature dies, you may return target Spirit card with mana value 1 or less from your graveyard to your hand.)";
const BROODBIRTH_VIPER: &str = "Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)\nWhenever this creature deals combat damage to a player, you may draw a card.";
const FERVOR: &str = "Creatures you control have haste. (They can attack and {T} as soon as they come under your control.)";
const DALEK_SQUADRON: &str = "Menace\nMyriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)";
const ZURGO_BELLSTRIKER: &str = "Zurgo can't block creatures with power 2 or greater.\nDash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)";
const MAYHEM_PATROL: &str = "Menace (This creature can't be blocked except by two or more creatures.)\nWhenever this creature attacks, target creature gets +1/+0 until end of turn.\nBlitz {1}{R} (If you cast this spell for its blitz cost, it gains haste and \"When this creature dies, draw a card.\" Sacrifice it at the beginning of the next end step.)";
const MECHANOZOA: &str = "When this creature enters, tap target artifact or creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)\nWarp {2}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)";
const IMPULSIVE_PILFERER: &str = "When this creature dies, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")\nEncore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)";
const FEATHER: &str = "Flying\nWhenever you cast an instant or sorcery spell that targets a creature you control, exile that card instead of putting it into your graveyard as it resolves. If you do, return it to your hand at the beginning of the next end step.";
const GIANT_GROWTH: &str = "Target creature gets +3/+3 until end of turn.";
const SURVIVAL_CACHE: &str = "You gain 2 life. Then if you have more life than an opponent, draw a card.\nRebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)";
const MOONLACE: &str = "Target spell or permanent becomes colorless.";
const ENDLESS_SWARM: &str = "Create a 1/1 green Snake creature token for each card in your hand.\nEpic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps, copy this spell except for its epic ability.)";
const TWINCAST: &str =
    "Copy target instant or sorcery spell. You may choose new targets for the copy.";
const CASTLE: &str = "Untapped creatures you control get +0/+2.";
const FIREBENDING_STUDENT: &str = "Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)\nFirebending X, where X is this creature's power. (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)";
const ROT_CURSE_RAKSHASA: &str = "Trample\nDecayed (This creature can't block. When it attacks, sacrifice it at end of combat.)\nRenew — {X}{B}{B}, Exile this card from your graveyard: Put a decayed counter on each of X target creatures. Activate only as a sorcery.";
const SHOCK: &str = "Shock deals 2 damage to any target.";
const LIGHTNING_BOLT: &str = "Lightning Bolt deals 3 damage to any target.";
const BENALISH_MARSHAL: &str = "Other creatures you control get +1/+1.";
const MONASTERY_SWIFTSPEAR: &str = "Haste\nProwess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)";
const DEADLY_DISPUTE: &str = "As an additional cost to cast this spell, sacrifice an artifact or creature.\nDraw two cards and create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")";
const ADRIX_AND_NEV: &str = "Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)\nIf one or more tokens would be created under your control, twice that many of those tokens are created instead.";
const LORD_OF_ATLANTIS: &str = "Other Merfolk get +1/+1 and have islandwalk. (They can't be blocked as long as defending player controls an Island.)";
const BONE_SPLINTERS: &str =
    "As an additional cost to cast this spell, sacrifice a creature.\nDestroy target creature.";
const SOLEMNITY: &str = "Players can't get counters.\nCounters can't be put on artifacts, creatures, enchantments, or lands.";
const MYCOSYNTH_LATTICE: &str = "All permanents are artifacts in addition to their other types.\nAll cards that aren't on the battlefield, spells, and permanents are colorless.\nPlayers may spend mana as though it were mana of any color.";
const ABERRANT: &str = "Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)\nTrample\nHeavy Power Hammer — Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.";
const LITHOBRAKING: &str = "Create a Lander token. Then you may sacrifice an artifact. When you do, Lithobraking deals 2 damage to each creature. (A Lander token is an artifact with \"{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.\")";
const LAPIS_ORB: &str = "{T}: Add {U}. When you spend this mana to cast a Dragon creature spell, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)";
const DRAGON_HATCHLING: &str = "Flying\n{R}: This creature gets +1/+0 until end of turn.";
const TENACIOUS_PUP: &str = "When this creature enters, you gain 1 life. You get a one-time boon with \"When you cast a creature spell, that creature enters with an additional +1/+1 counter, trample counter, and vigilance counter on it.\"";

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn creature<'a>(s: &'a mut GameScenario, p: PlayerId, name: &str, text: &str) -> CardBuilder<'a> {
    s.add_creature_from_oracle(p, name, 2, 4, text)
}

fn pyromancer(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    creature(s, p, "Prodigal Pyromancer", PRODIGAL_PYROMANCER).id()
}

fn transmuter(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    creature(s, p, "Neurok Transmuter", NEUROK_TRANSMUTER).id()
}

fn tawnos(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    creature(s, p, "Tawnos, Urza's Apprentice", TAWNOS).id()
}

fn echo(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    creature(s, p, "Echo, Perceptive Prodigy", ECHO).id()
}

fn archaic(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    creature(s, p, "Abstruse Archaic", ABSTRUSE_ARCHAIC).id()
}

fn rod(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    s.add_artifact_from_oracle(p, "Rod of Ruin", ROD_OF_RUIN)
        .id()
}

fn arena(s: &mut GameScenario, p: PlayerId) -> ObjectId {
    s.add_enchantment_from_oracle(p, "Phyrexian Arena", PHYREXIAN_ARENA)
        .with_color(vec![ManaColor::Black])
        .id()
}

/// A free instant in hand.
fn instant(s: &mut GameScenario, p: PlayerId, name: &str, text: &str) -> ObjectId {
    s.add_spell_to_hand_from_oracle(p, name, true, text)
        .with_mana_cost(ManaCost::zero())
        .id()
}

fn main_phase() -> GameScenario {
    let mut s = GameScenario::new();
    s.at_phase(Phase::PreCombatMain);
    s.with_library_top(P0, &["Plains"; 12]);
    s.with_library_top(P1, &["Plains"; 12]);
    s
}

/// P0's upkeep, with its beginning-of-upkeep triggers on the stack.
fn upkeep(mut s: GameScenario) -> GameRunner {
    s.at_phase(Phase::Untap);
    let mut r = s.build();
    r.advance_to_upkeep();
    order_triggers(&mut r);
    assert_eq!(r.state().phase, Phase::Upkeep);
    fill_mana(&mut r);
    r
}

fn started(s: GameScenario) -> GameRunner {
    let mut r = s.build();
    fill_mana(&mut r);
    r
}

fn fill_mana(r: &mut GameRunner) {
    for player in &mut r.state_mut().players {
        for ty in [
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
            ManaType::Colorless,
        ] {
            for _ in 0..8 {
                player
                    .mana_pool
                    .add(ManaUnit::new(ty, ObjectId(0), false, vec![]));
            }
        }
    }
}

fn order_triggers(r: &mut GameRunner) {
    while let WaitingFor::OrderTriggers { triggers, .. } = &r.state().waiting_for {
        let order = (0..triggers.len()).collect();
        r.act(GameAction::OrderTriggers { order })
            .expect("order triggers");
    }
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

fn cast_action(r: &GameRunner, spell: ObjectId) -> GameAction {
    GameAction::CastSpell {
        object_id: spell,
        card_id: r.state().objects[&spell].card_id,
        targets: vec![],
        payment_mode: CastPaymentMode::Auto,
    }
}

fn activation(source: ObjectId, ability_index: usize) -> GameAction {
    GameAction::ActivateAbility {
        source_id: source,
        ability_index,
        payment_mode: CastPaymentMode::Auto,
    }
}

/// The activation of the copy ability printed on `source`.
fn copy_action(r: &GameRunner, source: ObjectId) -> GameAction {
    let index = r.state().objects[&source]
        .abilities
        .iter()
        .position(|a| matches!(a.effect.as_ref(), Effect::CopySpell { .. }))
        .expect("copy ability");
    activation(source, index)
}

fn hand_to(r: &mut GameRunner, player: PlayerId) {
    let before = r.state().stack.len();
    for _ in 0..3 {
        match r.state().waiting_for {
            WaitingFor::Priority { player: holder } if holder == player => break,
            WaitingFor::Priority { .. } => {
                r.act(GameAction::PassPriority).expect("pass priority");
            }
            ref other => panic!("expected priority, got {other:?}"),
        }
    }
    assert_eq!(
        r.state().stack.len(),
        before,
        "handing over resolved nothing"
    );
    assert!(matches!(r.state().waiting_for, WaitingFor::Priority { player: p } if p == player));
}

/// `player` takes `action`, choosing `target` if the engine asks for one.
/// Returns the new stack entry.
fn take(
    r: &mut GameRunner,
    player: PlayerId,
    action: GameAction,
    target: Option<TargetRef>,
) -> ObjectId {
    hand_to(r, player);
    let before = r.state().stack.len();
    r.act(action).expect("action accepted");
    if matches!(r.state().waiting_for, WaitingFor::TargetSelection { .. }) {
        r.act(GameAction::ChooseTarget { target })
            .expect("target accepted");
    }
    assert_eq!(
        r.state().stack.len(),
        before + 1,
        "nothing reached the stack: {:?}",
        r.state().waiting_for
    );
    r.state().stack.back().expect("entry").id
}

/// `player` activates ability `index` of `source`.
fn activate(
    r: &mut GameRunner,
    player: PlayerId,
    source: ObjectId,
    index: usize,
    target: Option<TargetRef>,
) -> ObjectId {
    take(r, player, activation(source, index), target)
}

fn cast(r: &mut GameRunner, player: PlayerId, spell: ObjectId, target: ObjectId) -> ObjectId {
    let action = cast_action(r, spell);
    take(r, player, action, Some(TargetRef::Object(target)))
}

fn cycle(r: &mut GameRunner, player: PlayerId, card: ObjectId) -> ObjectId {
    let index = r.state().objects[&card]
        .abilities
        .iter()
        .position(|a| a.ability_tag == Some(AbilityTag::Cycling))
        .expect("cycling ability");
    let entry = activate(r, player, card, index, None);
    assert_eq!(r.state().objects[&card].zone, Zone::Graveyard);
    entry
}

/// The stack objects `player` may target when taking `action`. The engine picks
/// a sole legal target by itself, so that one is read from the new entry.
fn offered(r: &GameRunner, player: PlayerId, action: GameAction) -> Vec<ObjectId> {
    let mut probe = GameRunner::from_state(r.state().clone());
    hand_to(&mut probe, player);
    if probe.act(action).is_err() {
        return Vec::new();
    }
    current_offer(&probe)
}

fn current_offer(r: &GameRunner) -> Vec<ObjectId> {
    let targets = match &r.state().waiting_for {
        WaitingFor::TargetSelection { target_slots, .. }
        | WaitingFor::TriggerTargetSelection { target_slots, .. } => {
            target_slots[0].legal_targets.clone()
        }
        WaitingFor::Priority { .. } => r
            .state()
            .stack
            .back()
            .and_then(|entry| entry.ability())
            .map(|ability| ability.targets.clone())
            .unwrap_or_default(),
        other => panic!("unexpected prompt {other:?}"),
    };
    let mut ids: Vec<ObjectId> = targets
        .into_iter()
        .map(|target| match target {
            TargetRef::Object(id) => id,
            TargetRef::Player(player) => panic!("offered player {player:?}"),
        })
        .collect();
    ids.sort();
    ids
}

fn sorted<const N: usize>(mut ids: [ObjectId; N]) -> Vec<ObjectId> {
    ids.sort();
    ids.to_vec()
}

fn has_type(r: &GameRunner, id: ObjectId, ty: CoreType) -> bool {
    r.state().objects[&id].card_types.core_types.contains(&ty)
}

fn entry_of(r: &GameRunner, source: ObjectId) -> ObjectId {
    r.state()
        .stack
        .iter()
        .rev()
        .find(|entry| entry.source_id == source)
        .unwrap_or_else(|| panic!("no ability of {source:?} on the stack"))
        .id
}

/// Answers a prompt this suite does not care about. Returns `false` at priority.
fn answer_prompt(r: &mut GameRunner) -> bool {
    let action = match &r.state().waiting_for {
        WaitingFor::Priority { .. } => return false,
        WaitingFor::CopyRetarget { .. } => GameAction::KeepAllCopyTargets,
        WaitingFor::OrderTriggers { triggers, .. } => GameAction::OrderTriggers {
            order: (0..triggers.len()).collect(),
        },
        WaitingFor::ScryChoice { cards, .. } => GameAction::SelectCards {
            cards: cards.clone(),
        },
        WaitingFor::NamedChoice { options, .. } => GameAction::ChooseOption {
            choice: options[0].clone(),
        },
        other => panic!("unexpected prompt {other:?}"),
    };
    r.act(action).expect("prompt answered");
    true
}

/// Resolves the top entry, leaving everything under it on the stack.
fn resolve_top(r: &mut GameRunner) {
    let top = r.state().stack.back().expect("stack entry").id;
    for _ in 0..12 {
        if answer_prompt(r) {
            continue;
        }
        if !r.state().stack.iter().any(|entry| entry.id == top) {
            return;
        }
        r.act(GameAction::PassPriority).expect("pass priority");
    }
    panic!("the top entry did not resolve: {:?}", r.state().waiting_for);
}

fn resolve_all(r: &mut GameRunner) {
    while !r.state().stack.is_empty() {
        resolve_top(r);
    }
    assert!(matches!(r.state().waiting_for, WaitingFor::Priority { .. }));
}

fn at(player: PlayerId) -> Option<TargetRef> {
    Some(TargetRef::Player(player))
}

fn on(object: ObjectId) -> Option<TargetRef> {
    Some(TargetRef::Object(object))
}

// ---------------------------------------------------------------------------
// The quality, on copies and counters
// ---------------------------------------------------------------------------

/// V1. Weaver of Harmony copies an enchantment's trigger, and is not offered a
/// creature's ability or an opponent's enchantment trigger.
#[test]
fn copy_is_limited_to_an_enchantment_source_you_control() {
    let mut s = main_phase();
    let weaver = creature(&mut s, P0, "Weaver of Harmony", WEAVER_OF_HARMONY).id();
    let arena = arena(&mut s, P0);
    let pyro = pyromancer(&mut s, P0);
    let vortex = s
        .add_enchantment_from_oracle(P1, "Sulfuric Vortex", SULFURIC_VORTEX)
        .id();
    let mut r = upkeep(s);
    activate(&mut r, P0, pyro, 0, at(P1));
    let arena_trigger = entry_of(&r, arena);
    entry_of(&r, vortex);

    let copy = copy_action(&r, weaver);
    assert_eq!(offered(&r, P0, copy.clone()), [arena_trigger]);

    let hand = r.state().players[0].hand.len();
    take(&mut r, P0, copy, on(arena_trigger));
    resolve_all(&mut r);
    // The Arena trigger and one copy of it; the Vortex deals 2.
    assert_eq!(r.state().players[0].hand.len(), hand + 2);
    assert_eq!(r.life(P0), 20 - 2 - 2);
    assert_eq!(r.life(P1), 19);
}

/// V2. The same two triggers get opposite answers from a creature and an artifact
/// quality. The Wellspring has already left the battlefield.
#[test]
fn copy_reads_creature_and_artifact_qualities() {
    let mut s = main_phase();
    let echo = echo(&mut s, P0);
    let tawnos = tawnos(&mut s, P0);
    let scientist = creature(&mut s, P0, "Scientist Supreme of A.I.M.", SCIENTIST_SUPREME).id();
    let wellspring = s
        .add_artifact_from_oracle(P0, "Ichor Wellspring", ICHOR_WELLSPRING)
        .id();
    let rager = s
        .add_creature_to_hand_from_oracle(P0, "Phyrexian Rager", 2, 2, PHYREXIAN_RAGER)
        .with_mana_cost(ManaCost::zero())
        .id();
    let disenchant = instant(&mut s, P0, "Disenchant", DISENCHANT);
    let mut r = started(s);
    let rager_cast = cast_action(&r, rager);
    take(&mut r, P0, rager_cast, None);
    resolve_top(&mut r);
    let rager_trigger = entry_of(&r, rager);
    cast(&mut r, P0, disenchant, wellspring);
    resolve_top(&mut r);
    let wellspring_trigger = entry_of(&r, wellspring);
    assert_eq!(r.state().stack.len(), 2);

    assert_eq!(offered(&r, P0, copy_action(&r, echo)), [rager_trigger]);
    assert_eq!(
        offered(&r, P0, copy_action(&r, tawnos)),
        [wellspring_trigger]
    );
    assert_eq!(
        offered(&r, P0, copy_action(&r, scientist)),
        [wellspring_trigger]
    );
}

/// V3. Rust counters an artifact's ability and is not offered a creature's.
#[test]
fn counter_is_limited_to_an_artifact_source() {
    let mut s = main_phase();
    let rod = rod(&mut s, P0);
    let pyro = pyromancer(&mut s, P0);
    let rust = instant(&mut s, P1, "Rust", RUST);
    let mut r = started(s);
    let rod_ability = activate(&mut r, P0, rod, 0, at(P1));
    activate(&mut r, P0, pyro, 0, at(P1));

    assert_eq!(offered(&r, P1, cast_action(&r, rust)), [rod_ability]);
    cast(&mut r, P1, rust, rod_ability);
    resolve_all(&mut r);
    assert_eq!(r.life(P1), 19, "only the Pyromancer's damage is dealt");
}

/// V4. CR 702.6a: equip is an activated ability of the Equipment.
#[test]
fn counter_reads_the_source_of_an_equip_ability() {
    let mut s = main_phase();
    let bonesplitter = s
        .add_artifact_from_oracle(P0, "Bonesplitter", BONESPLITTER)
        .with_subtypes(vec!["Equipment"])
        .id();
    let pyro = pyromancer(&mut s, P0);
    let ouphe = creature(&mut s, P1, "Brown Ouphe", BROWN_OUPHE).id();
    let mut r = started(s);
    let equip = GameAction::Equip {
        equipment_id: bonesplitter,
        target_id: pyro,
    };
    r.act(equip.clone()).expect("announce equip");
    if matches!(r.state().waiting_for, WaitingFor::EquipTarget { .. }) {
        r.act(equip).expect("equip target");
    }
    let equip_entry = r.state().stack.back().expect("equip").id;
    activate(&mut r, P0, pyro, 0, at(P1));
    assert_eq!(r.state().stack.len(), 2);

    assert_eq!(offered(&r, P1, activation(ouphe, 0)), [equip_entry]);
    activate(&mut r, P1, ouphe, 0, on(equip_entry));
    resolve_all(&mut r);
    assert_eq!(r.state().objects[&bonesplitter].attached_to, None);
    assert_eq!(r.life(P1), 19);
}

/// V5. A disjunction (Green Slime) and a negation (Dissonant Wave).
#[test]
fn counter_reads_disjoined_and_negated_qualities() {
    let mut s = main_phase();
    let arena = arena(&mut s, P0);
    let rod = rod(&mut s, P0);
    let pyro = pyromancer(&mut s, P0);
    let slime = s
        .add_creature_to_hand_from_oracle(P1, "Green Slime", 2, 2, GREEN_SLIME)
        .with_mana_cost(ManaCost::zero())
        .id();
    let wave = instant(&mut s, P1, "Dissonant Wave", DISSONANT_WAVE);
    let mut r = upkeep(s);
    let arena_trigger = entry_of(&r, arena);
    let rod_ability = activate(&mut r, P0, rod, 0, at(P1));
    activate(&mut r, P0, pyro, 0, at(P1));

    let noncreature = sorted([arena_trigger, rod_ability]);
    assert_eq!(offered(&r, P1, cast_action(&r, wave)), noncreature);

    let slime_cast = cast_action(&r, slime);
    take(&mut r, P1, slime_cast, None);
    while !matches!(
        r.state().waiting_for,
        WaitingFor::TriggerTargetSelection { .. }
    ) {
        r.act(GameAction::PassPriority).expect("resolve the Slime");
    }
    assert_eq!(current_offer(&r), noncreature);
}

/// V6. Ayesha Tanaka keeps her "unless" payment beside the quality.
#[test]
fn counter_unless_pay_keeps_the_source_quality() {
    for pay in [true, false] {
        let mut s = main_phase();
        let rod = rod(&mut s, P0);
        let pyro = pyromancer(&mut s, P0);
        let ayesha = s
            .add_creature(P1, "Ayesha Tanaka", 2, 2)
            .from_oracle_text_with_keywords(&["Banding"], AYESHA_TANAKA)
            .id();
        let mut r = started(s);
        let rod_ability = activate(&mut r, P0, rod, 0, at(P1));
        activate(&mut r, P0, pyro, 0, at(P1));

        assert_eq!(offered(&r, P1, activation(ayesha, 0)), [rod_ability]);
        activate(&mut r, P1, ayesha, 0, on(rod_ability));
        r.act(GameAction::PassPriority).unwrap();
        r.act(GameAction::PassPriority).unwrap();
        assert!(
            matches!(r.state().waiting_for, WaitingFor::UnlessPayment { player, .. } if player == P0),
            "{:?}",
            r.state().waiting_for
        );
        r.act(GameAction::PayUnlessCost { pay }).unwrap();
        resolve_all(&mut r);
        assert_eq!(r.life(P1), if pay { 18 } else { 19 });
    }
}

// ---------------------------------------------------------------------------
// Which object is judged
// ---------------------------------------------------------------------------

/// V7. CR 113.7a: a source sacrificed for the ability is judged as it last
/// existed on the battlefield.
#[test]
fn a_sacrificed_source_is_judged_by_last_known_information() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let transmuter = transmuter(&mut s, P0);
        let fanatic = creature(&mut s, P0, "Mogg Fanatic", MOGG_FANATIC).id();
        let rust = instant(&mut s, P1, "Rust", RUST);
        let mut r = started(s);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(fanatic));
            resolve_top(&mut r);
        }
        assert_eq!(has_type(&r, fanatic, CoreType::Artifact), artifact);
        let ability = activate(&mut r, P0, fanatic, 0, at(P1));
        assert_eq!(r.state().objects[&fanatic].zone, Zone::Graveyard);
        assert!(!has_type(&r, fanatic, CoreType::Artifact));

        let expected = if artifact { vec![ability] } else { vec![] };
        assert_eq!(offered(&r, P1, cast_action(&r, rust)), expected);
    }
}

/// V7b. CR 603.7e + CR 113.7a: a delayed ability has the source of the ability
/// that created it. That source is a token, which ceased to exist a turn ago.
#[test]
fn a_delayed_ability_of_a_sacrificed_token_keeps_its_source() {
    let mut s = main_phase();
    s.at_phase(Phase::PostCombatMain);
    let tawnos = tawnos(&mut s, P0);
    let pyro = pyromancer(&mut s, P0);
    s.add_artifact_from_oracle(P0, "Mirrorworks", MIRRORWORKS);
    let bauble = s
        .add_artifact_to_hand_from_oracle(P0, "Mishra's Bauble", MISHRAS_BAUBLE)
        .with_mana_cost(ManaCost::zero())
        .id();
    let mut r = started(s);
    let bauble_cast = cast_action(&r, bauble);
    take(&mut r, P0, bauble_cast, None);
    resolve_top(&mut r);
    while !matches!(
        r.state().waiting_for,
        WaitingFor::OptionalEffectChoice { .. }
    ) {
        r.act(GameAction::PassPriority)
            .expect("resolve Mirrorworks");
    }
    r.act(GameAction::DecideOptionalEffect { accept: true })
        .expect("pay {2}");
    let token = r
        .state()
        .battlefield
        .iter()
        .copied()
        .find(|id| r.state().objects[id].is_token)
        .expect("a token Bauble");

    activate(&mut r, P0, token, 0, at(P1));
    resolve_all(&mut r);
    assert!(!r.state().objects.contains_key(&token), "the token is gone");
    r.advance_to_upkeep();
    assert_eq!(r.state().phase, Phase::Upkeep);
    assert_eq!(r.state().stack.len(), 1, "the delayed draw");
    let draw = r.state().stack.back().expect("delayed draw").id;
    fill_mana(&mut r);
    activate(&mut r, P0, pyro, 0, at(P1));

    assert_eq!(offered(&r, P0, copy_action(&r, tawnos)), [draw]);
}

/// V7c. CR 603.7e + CR 113.7a: the same for a card. In the graveyard it is no
/// artifact, and the step in which it was sacrificed is over.
#[test]
fn a_delayed_ability_of_a_sacrificed_card_keeps_its_source() {
    for artifact in [true, false] {
        let mut s = main_phase();
        s.at_phase(Phase::PostCombatMain);
        let tawnos = tawnos(&mut s, P0);
        let echo = echo(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let transluminant = creature(&mut s, P0, "Transluminant", TRANSLUMINANT).id();
        let mut r = started(s);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(transluminant));
            resolve_top(&mut r);
        }
        assert_eq!(has_type(&r, transluminant, CoreType::Artifact), artifact);
        activate(&mut r, P0, transluminant, 0, None);
        resolve_all(&mut r);
        r.advance_to_end_step();
        assert_eq!(r.state().phase, Phase::End);
        assert_eq!(r.state().objects[&transluminant].zone, Zone::Graveyard);
        assert!(!has_type(&r, transluminant, CoreType::Artifact));
        assert_eq!(r.state().stack.len(), 1, "the delayed token creation");
        let delayed = r.state().stack.back().expect("delayed ability").id;
        fill_mana(&mut r);
        let rod_ability = activate(&mut r, P0, rod, 0, at(P1));

        let expected = if artifact {
            sorted([delayed, rod_ability])
        } else {
            vec![rod_ability]
        };
        assert_eq!(offered(&r, P0, copy_action(&r, tawnos)), expected);
        assert_eq!(offered(&r, P0, copy_action(&r, echo)), [delayed]);
    }
}

/// V7d. CR 603.7e + CR 113.7 + CR 400.7: unearth is activated from the
/// graveyard, so its delayed exile comes from the card that was there. The
/// permanent it returned is a new object, whose types say nothing about it.
#[test]
fn the_delayed_exile_of_unearth_comes_from_the_graveyard_card() {
    for artifact_card in [false, true] {
        let mut s = main_phase();
        s.at_phase(Phase::PostCombatMain);
        let tawnos = tawnos(&mut s, P0);
        let echo = echo(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let card = if artifact_card {
            s.add_creature_to_graveyard(P0, "Ashnod's Harvester", 3, 1)
                .as_artifact_creature()
                .from_oracle_text_with_keywords(&["Unearth"], ASHNODS_HARVESTER)
                .id()
        } else {
            s.add_creature_to_graveyard(P0, "Dregscape Zombie", 2, 1)
                .from_oracle_text_with_keywords(&["Unearth"], DREGSCAPE_ZOMBIE)
                .id()
        };
        let mut r = started(s);
        assert_eq!(has_type(&r, card, CoreType::Artifact), artifact_card);
        let unearth = r.state().objects[&card]
            .abilities
            .iter()
            .position(|a| a.activation_zone == Some(Zone::Graveyard))
            .expect("unearth ability");
        activate(&mut r, P0, card, unearth, None);
        resolve_all(&mut r);
        assert_eq!(r.state().objects[&card].zone, Zone::Battlefield);
        // Give the permanent the opposite answer.
        activate(&mut r, P0, transmuter, usize::from(artifact_card), on(card));
        resolve_all(&mut r);
        r.advance_to_end_step();
        assert_eq!(r.state().phase, Phase::End);
        assert_eq!(r.state().objects[&card].zone, Zone::Battlefield);
        assert_eq!(has_type(&r, card, CoreType::Artifact), !artifact_card);
        assert_eq!(r.state().stack.len(), 1, "the delayed exile");
        let exile = r.state().stack.back().expect("delayed exile").id;
        fill_mana(&mut r);
        let rod_ability = activate(&mut r, P0, rod, 0, at(P1));

        let expected = if artifact_card {
            sorted([exile, rod_ability])
        } else {
            vec![rod_ability]
        };
        assert_eq!(offered(&r, P0, copy_action(&r, tawnos)), expected);
        assert_eq!(offered(&r, P0, copy_action(&r, echo)), [exile]);
    }
}

/// V7e. CR 113.7a + CR 608.2h: a source that changed after its delayed ability
/// was created, and left in an earlier step, is judged as it last existed.
#[test]
fn a_delayed_ability_reads_a_source_that_left_in_an_earlier_step() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let echo = echo(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let kami = s
            .add_creature(P0, "Deathknell Kami", 0, 1)
            .from_oracle_text_with_keywords(&["Flying", "Soulshift"], DEATHKNELL_KAMI)
            .id();
        let murder = instant(&mut s, P0, "Murder", MURDER);
        let mut r = started(s);
        activate(&mut r, P0, kami, 0, None);
        resolve_all(&mut r);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(kami));
            resolve_all(&mut r);
        }
        assert_eq!(has_type(&r, kami, CoreType::Artifact), artifact);
        cast(&mut r, P0, murder, kami);
        resolve_all(&mut r);
        assert_eq!(r.state().phase, Phase::PreCombatMain);
        assert_eq!(r.state().objects[&kami].zone, Zone::Graveyard);
        r.advance_to_combat();
        r.declare_attackers(&[]).expect("no attack");
        r.advance_to_end_step();
        assert_eq!(r.state().phase, Phase::End);
        assert_eq!(r.state().stack.len(), 1, "the delayed sacrifice");
        let sacrifice = r.state().stack.back().expect("delayed sacrifice").id;
        fill_mana(&mut r);
        let rod_ability = activate(&mut r, P0, rod, 0, at(P1));

        let expected = if artifact {
            sorted([sacrifice, rod_ability])
        } else {
            vec![rod_ability]
        };
        assert_eq!(offered(&r, P0, copy_action(&r, tawnos)), expected);
        assert_eq!(offered(&r, P0, copy_action(&r, echo)), [sacrifice]);
    }
}

/// V8. CR 400.7: a permanent that was exiled and returned is a new object, so its
/// types say nothing about the source of the old object's ability.
#[test]
fn a_returned_permanent_is_not_the_source() {
    for old_is_artifact in [true, false] {
        let mut s = main_phase();
        let transmuter = transmuter(&mut s, P0);
        let pyro = pyromancer(&mut s, P0);
        let cloudshift = instant(&mut s, P0, "Cloudshift", CLOUDSHIFT);
        let rust = instant(&mut s, P1, "Rust", RUST);
        let mut r = started(s);
        if old_is_artifact {
            activate(&mut r, P0, transmuter, 0, on(pyro));
            resolve_top(&mut r);
        }
        let ability = activate(&mut r, P0, pyro, 0, at(P1));
        cast(&mut r, P0, cloudshift, pyro);
        resolve_top(&mut r);
        if !old_is_artifact {
            activate(&mut r, P0, transmuter, 0, on(pyro));
            resolve_top(&mut r);
        }
        assert_eq!(r.state().objects[&pyro].zone, Zone::Battlefield);
        assert_eq!(has_type(&r, pyro, CoreType::Artifact), !old_is_artifact);

        let expected = if old_is_artifact {
            vec![ability]
        } else {
            vec![]
        };
        assert_eq!(offered(&r, P1, cast_action(&r, rust)), expected);
    }
}

/// V9. A cycled card is the source from the graveyard, and once it has left the
/// graveyard, as it last existed there.
#[test]
fn a_cycled_card_is_the_source() {
    let mut s = main_phase();
    let tawnos = tawnos(&mut s, P0);
    let hulk = s
        .add_creature_to_hand_from_oracle(P0, "Glassdust Hulk", 3, 4, GLASSDUST_HULK)
        .as_artifact_creature()
        .id();
    let meadow = s
        .add_land_to_hand(P0, "Drifting Meadow")
        .from_oracle_text(DRIFTING_MEADOW)
        .id();
    let mut r = started(s);
    let hulk_cycling = cycle(&mut r, P0, hulk);
    cycle(&mut r, P0, meadow);
    assert_eq!(offered(&r, P0, copy_action(&r, tawnos)), [hulk_cycling]);

    let mut s = main_phase();
    let tawnos = self::tawnos(&mut s, P0);
    let mycosynth = s
        .add_artifact_from_oracle(P0, "Encroaching Mycosynth", ENCROACHING_MYCOSYNTH)
        .id();
    let drake = s
        .add_creature_to_hand_from_oracle(P0, "Pendrell Drake", 2, 3, PENDRELL_DRAKE)
        .id();
    let meadow = s
        .add_land_to_hand(P0, "Drifting Meadow")
        .from_oracle_text(DRIFTING_MEADOW)
        .id();
    let crypt = s
        .add_artifact_from_oracle(P1, "Tormod's Crypt", TORMODS_CRYPT)
        .id();
    let disenchant = instant(&mut s, P1, "Disenchant", DISENCHANT);
    let mut r = started(s);
    let drake_cycling = cycle(&mut r, P0, drake);
    cycle(&mut r, P0, meadow);
    assert!(has_type(&r, drake, CoreType::Artifact));
    activate(&mut r, P1, crypt, 0, at(P0));
    resolve_top(&mut r);
    assert_eq!(r.state().objects[&drake].zone, Zone::Exile);
    assert_eq!(r.state().objects[&meadow].zone, Zone::Exile);
    cast(&mut r, P1, disenchant, mycosynth);
    resolve_top(&mut r);
    assert!(!has_type(&r, drake, CoreType::Artifact));
    assert_eq!(offered(&r, P0, copy_action(&r, tawnos)), [drake_cycling]);
}

/// V9b. CR 702.57a: a forecast card stays in hand. Discarded, it leaves no
/// record of the object that was there, so the card in its new zone answers.
#[test]
fn a_forecast_card_that_left_hand_is_still_the_source() {
    let mut s = main_phase();
    let echo = echo(&mut s, P0);
    let mongrel = creature(&mut s, P0, "Wild Mongrel", WILD_MONGREL).id();
    let merfolk = [(); 2].map(|()| {
        creature(&mut s, P0, "Sandbar Merfolk", SANDBAR_MERFOLK)
            .with_color(vec![ManaColor::Blue])
            .id()
    });
    let hussar = s
        .add_creature_to_hand(P0, "Sky Hussar", 4, 3)
        .from_oracle_text_with_keywords(&["Flying", "Forecast"], SKY_HUSSAR)
        .id();
    let skyscribing = s
        .add_spell_to_hand(P0, "Skyscribing", false)
        .from_oracle_text_with_keywords(&["Forecast"], SKYSCRIBING)
        .id();
    let mut r = upkeep(s);

    let mut forecast = |card: ObjectId, tapped: &[ObjectId]| {
        let index = r.state().objects[&card]
            .abilities
            .iter()
            .position(|a| match &a.cost {
                Some(AbilityCost::Composite { costs }) => costs
                    .iter()
                    .any(|cost| matches!(cost, AbilityCost::Reveal { .. })),
                _ => false,
            })
            .expect("forecast ability");
        hand_to(&mut r, P0);
        r.act(activation(card, index)).expect("forecast");
        if matches!(r.state().waiting_for, WaitingFor::PayCost { .. }) {
            r.act(GameAction::SelectCards {
                cards: tapped.to_vec(),
            })
            .expect("tap for forecast");
        }
        let entry = entry_of(&r, card);
        r.act(activation(mongrel, 0)).expect("Wild Mongrel");
        if matches!(r.state().waiting_for, WaitingFor::PayCost { .. }) {
            r.act(GameAction::SelectCards { cards: vec![card] })
                .expect("discard");
        }
        assert_eq!(r.state().objects[&card].zone, Zone::Graveyard);
        entry
    };
    let hussar_forecast = forecast(hussar, &merfolk);
    let skyscribing_forecast = forecast(skyscribing, &[]);

    let offer = offered(&r, P0, copy_action(&r, echo));
    assert!(offer.contains(&hussar_forecast), "{offer:?}");
    assert!(!offer.contains(&skyscribing_forecast), "{offer:?}");
}

/// V10a. CR 608.2b: a counter's target is checked again on resolution.
#[test]
fn counter_rechecks_the_source_quality_on_resolution() {
    for respond in [true, false] {
        let mut s = main_phase();
        let transmuter = transmuter(&mut s, P0);
        let pyro = pyromancer(&mut s, P0);
        let rust = instant(&mut s, P1, "Rust", RUST);
        let mut r = started(s);
        activate(&mut r, P0, transmuter, 0, on(pyro));
        resolve_top(&mut r);
        let ability = activate(&mut r, P0, pyro, 0, at(P1));
        cast(&mut r, P1, rust, ability);
        if respond {
            activate(&mut r, P0, transmuter, 1, on(pyro));
            resolve_top(&mut r);
            assert!(!has_type(&r, pyro, CoreType::Artifact));
        }
        resolve_all(&mut r);
        assert_eq!(r.life(P1), if respond { 19 } else { 20 });
    }
}

/// V10b. CR 608.2b: so is a copy's.
#[test]
fn copy_rechecks_the_source_quality_on_resolution() {
    for respond in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let pyro = pyromancer(&mut s, P0);
        let mut r = started(s);
        activate(&mut r, P0, transmuter, 0, on(pyro));
        resolve_top(&mut r);
        let ability = activate(&mut r, P0, pyro, 0, at(P1));
        let copy = copy_action(&r, tawnos);
        take(&mut r, P0, copy, on(ability));
        if respond {
            activate(&mut r, P0, transmuter, 1, on(pyro));
            resolve_top(&mut r);
            assert!(!has_type(&r, pyro, CoreType::Artifact));
        }
        resolve_all(&mut r);
        assert_eq!(r.life(P1), if respond { 19 } else { 18 });
    }
}

/// V12. CR 702.26b: a phased-out source is judged by last known information.
#[test]
fn a_phased_out_source_keeps_its_quality() {
    let mut s = main_phase();
    let rod = rod(&mut s, P0);
    let ripple = instant(&mut s, P0, "Reality Ripple", REALITY_RIPPLE);
    let rust = instant(&mut s, P1, "Rust", RUST);
    let mut r = started(s);
    let ability = activate(&mut r, P0, rod, 0, at(P1));
    cast(&mut r, P0, ripple, rod);
    resolve_top(&mut r);
    assert!(r.state().objects[&rod].is_phased_out());
    assert_eq!(offered(&r, P1, cast_action(&r, rust)), [ability]);
}

/// V13. CR 707.10b: a copy of an ability has the original's source.
#[test]
fn a_copied_ability_keeps_its_source() {
    let mut s = main_phase();
    let tawnos = tawnos(&mut s, P0);
    let echo = echo(&mut s, P0);
    let rod = rod(&mut s, P0);
    let pyro = pyromancer(&mut s, P0);
    let rust = instant(&mut s, P1, "Rust", RUST);
    let mut r = started(s);
    let mut copied = |source: ObjectId, copier: ObjectId| {
        let original = activate(&mut r, P0, source, 0, at(P1));
        let copy = copy_action(&r, copier);
        take(&mut r, P0, copy, on(original));
        resolve_top(&mut r);
        while answer_prompt(&mut r) {}
        let copy = r.state().stack.back().expect("copy").id;
        assert_ne!(copy, original);
        (original, copy)
    };
    copied(pyro, echo);
    let (rod_ability, rod_copy) = copied(rod, tawnos);
    assert_eq!(r.state().stack.len(), 4);

    assert_eq!(
        offered(&r, P1, cast_action(&r, rust)),
        sorted([rod_ability, rod_copy])
    );
    cast(&mut r, P1, rust, rod_copy);
    resolve_all(&mut r);
    assert_eq!(r.life(P1), 20 - 3);
}

// ---------------------------------------------------------------------------
// Delayed abilities that a keyword or a replacement effect creates
// ---------------------------------------------------------------------------

/// Answers prompts and passes priority until `done`: accepts optional effects,
/// declares no attack, and blocks with `blocks`.
fn drive(r: &mut GameRunner, blocks: &[(ObjectId, ObjectId)], done: impl Fn(&GameRunner) -> bool) {
    for _ in 0..400 {
        if matches!(r.state().waiting_for, WaitingFor::Priority { .. }) && done(r) {
            return;
        }
        let action = match &r.state().waiting_for {
            WaitingFor::Priority { .. } => GameAction::PassPriority,
            WaitingFor::OptionalEffectChoice { .. } => {
                GameAction::DecideOptionalEffect { accept: true }
            }
            WaitingFor::DeclareAttackers { .. } => GameAction::DeclareAttackers {
                attacks: vec![],
                bands: vec![],
            },
            WaitingFor::DeclareBlockers { player, .. } => GameAction::DeclareBlockers {
                assignments: if *player == P1 {
                    blocks.to_vec()
                } else {
                    vec![]
                },
            },
            WaitingFor::AssignCombatDamage {
                total_damage,
                blockers,
                ..
            } => GameAction::AssignCombatDamage {
                mode: CombatDamageAssignmentMode::Normal,
                assignments: vec![(blockers[0].blocker_id, *total_damage)],
                trample_damage: 0,
                controller_damage: 0,
            },
            WaitingFor::DiscardToHandSize { cards, count, .. } => GameAction::SelectCards {
                cards: cards[..*count].to_vec(),
            },
            _ => {
                assert!(answer_prompt(r));
                continue;
            }
        };
        r.act(action).expect("prompt answered");
    }
    panic!("never reached: {:?}", r.state().waiting_for);
}

fn top(r: &GameRunner) -> ObjectId {
    r.state().stack.back().expect("stack entry").id
}

/// Puts P0's Rod of Ruin ability on the stack, then checks that `copier` may
/// target it, and may target `ability` exactly when `legal`.
fn assert_copier_offered(
    r: &GameRunner,
    copier: ObjectId,
    rod: ObjectId,
    ability: ObjectId,
    legal: bool,
) {
    assert!(r.state().stack.iter().any(|entry| entry.id == ability));
    let mut probe = GameRunner::from_state(r.state().clone());
    fill_mana(&mut probe);
    let rod_ability = activate(&mut probe, P0, rod, 0, at(P1));
    let offer = offered(&probe, P0, copy_action(&probe, copier));
    assert!(offer.contains(&rod_ability), "{offer:?}");
    assert_eq!(offer.contains(&ability), legal, "{offer:?}");
}

fn token_named(r: &GameRunner, name: &str) -> ObjectId {
    r.state()
        .battlefield
        .iter()
        .copied()
        .find(|id| r.state().objects[id].is_token && r.state().objects[id].name == name)
        .unwrap_or_else(|| panic!("no {name} token"))
}

/// V7f. CR 603.7e + CR 113.7a: myriad's delayed exile comes from the creature
/// with myriad, here as it last existed before it died in combat.
#[test]
fn the_delayed_exile_of_myriad_comes_from_the_attacker() {
    for artifact in [true, false] {
        let mut s = GameScenario::new_n_player(3, 42);
        s.at_phase(Phase::PreCombatMain);
        let tawnos = tawnos(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let viper = s
            .add_creature(P0, "Broodbirth Viper", 3, 3)
            .from_oracle_text_with_keywords(&["Myriad"], BROODBIRTH_VIPER)
            .id();
        let wurm = s.add_creature(P1, "Craw Wurm", 6, 4).id();
        s.with_library_top(P0, &["Plains"; 12]);
        let mut r = started(s);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(viper));
            resolve_all(&mut r);
        }
        assert_eq!(has_type(&r, viper, CoreType::Artifact), artifact);
        r.advance_to_combat();
        r.declare_attackers(&[(viper, AttackTarget::Player(P1))])
            .expect("attack");
        drive(&mut r, &[(wurm, viper)], |r| {
            r.state().phase == Phase::EndCombat && !r.state().stack.is_empty()
        });
        assert_eq!(r.state().objects[&viper].zone, Zone::Graveyard);
        assert!(!has_type(&r, viper, CoreType::Artifact));
        let token = token_named(&r, "Broodbirth Viper");

        let exile = entry_of(&r, viper);
        assert_copier_offered(&r, tawnos, rod, exile, artifact);
        resolve_all(&mut r);
        assert!(!r.state().battlefield.contains(&token));
    }
}

/// V7g. The same when the creature with myriad was a token, which has ceased to
/// exist (CR 704.5d).
#[test]
fn the_delayed_exile_of_myriad_keeps_a_token_attacker_as_its_source() {
    let mut s = GameScenario::new_n_player(3, 42);
    s.at_phase(Phase::PreCombatMain);
    let tawnos = tawnos(&mut s, P0);
    let echo = echo(&mut s, P0);
    let archaic = archaic(&mut s, P0);
    let rod = rod(&mut s, P0);
    s.add_artifact_from_oracle(P0, "Mirrorworks", MIRRORWORKS);
    s.add_enchantment_from_oracle(P0, "Fervor", FERVOR);
    let squadron = s
        .add_creature_to_hand(P0, "Dalek Squadron", 3, 3)
        .as_artifact_creature()
        .from_oracle_text_with_keywords(&["Menace", "Myriad"], DALEK_SQUADRON)
        .with_mana_cost(ManaCost::zero())
        .with_color(vec![ManaColor::Black])
        .id();
    let wurms = [(); 2].map(|()| s.add_creature(P1, "Craw Wurm", 6, 4).id());
    let mut r = started(s);
    let squadron_cast = cast_action(&r, squadron);
    take(&mut r, P0, squadron_cast, None);
    drive(&mut r, &[], |r| r.state().stack.is_empty());
    let attacker = token_named(&r, "Dalek Squadron");
    r.advance_to_combat();
    r.declare_attackers(&[(attacker, AttackTarget::Player(P1))])
        .expect("attack");
    drive(&mut r, &wurms.map(|wurm| (wurm, attacker)), |r| {
        r.state().phase == Phase::EndCombat && !r.state().stack.is_empty()
    });
    assert!(!r.state().objects.contains_key(&attacker));

    let exile = entry_of(&r, attacker);
    assert_copier_offered(&r, tawnos, rod, exile, true);
    // A black source: the last known information is that of the token.
    assert_copier_offered(&r, archaic, rod, exile, false);
    fill_mana(&mut r);
    assert_eq!(offered(&r, P0, copy_action(&r, echo)), [exile]);
}

/// V7h. CR 603.7g + CR 400.7: dash, blitz and warp are static abilities of the
/// spell, so the spell is the source of the delayed ability. The permanent is a
/// new object, which the ability still finds.
#[test]
fn the_delayed_ability_of_dash_blitz_and_warp_comes_from_the_spell() {
    let cases = [
        ("Zurgo Bellstriker", ZURGO_BELLSTRIKER, "Dash", false),
        ("Mayhem Patrol", MAYHEM_PATROL, "Blitz", false),
        ("Mechanozoa", MECHANOZOA, "Warp", true),
    ];
    for (name, text, keyword, artifact_spell) in cases {
        let left_to = match keyword {
            "Dash" => Zone::Hand,
            "Blitz" => Zone::Graveyard,
            _ => Zone::Exile,
        };
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let mut card = s.add_creature_to_hand(P0, name, 2, 2);
        if artifact_spell {
            card.as_artifact_creature();
        }
        let card = card
            .from_oracle_text_with_keywords(&[keyword], text)
            .with_mana_cost(ManaCost::generic(6))
            .id();
        let mut r = started(s);
        r.cast(card)
            .alternative_cast(AlternativeCastDecision::Alternative)
            .commit();
        resolve_all(&mut r);
        assert_eq!(r.state().objects[&card].zone, Zone::Battlefield, "{name}");
        // Give the permanent the opposite answer.
        activate(
            &mut r,
            P0,
            transmuter,
            usize::from(artifact_spell),
            on(card),
        );
        resolve_all(&mut r);
        assert_eq!(has_type(&r, card, CoreType::Artifact), !artifact_spell);
        drive(&mut r, &[], |r| r.state().phase == Phase::End);
        assert_eq!(r.state().stack.len(), 1, "{name}: the delayed ability");

        assert_copier_offered(&r, tawnos, rod, top(&r), artifact_spell);
        resolve_top(&mut r);
        assert_eq!(r.state().objects[&card].zone, left_to, "{name}");
    }
}

/// V7i. CR 603.7c + CR 400.7: a permanent that was dashed in and then exiled and
/// returned is a new object, which the delayed ability does not affect.
#[test]
fn a_blinked_dash_permanent_stays() {
    for blink in [true, false] {
        let mut s = main_phase();
        let zurgo = s
            .add_creature_to_hand(P0, "Zurgo Bellstriker", 2, 2)
            .from_oracle_text_with_keywords(&["Dash"], ZURGO_BELLSTRIKER)
            .with_mana_cost(ManaCost::generic(6))
            .id();
        let cloudshift = instant(&mut s, P0, "Cloudshift", CLOUDSHIFT);
        let mut r = started(s);
        r.cast(zurgo)
            .alternative_cast(AlternativeCastDecision::Alternative)
            .commit();
        resolve_all(&mut r);
        if blink {
            cast(&mut r, P0, cloudshift, zurgo);
            resolve_all(&mut r);
        }
        drive(&mut r, &[], |r| r.state().phase == Phase::End);
        assert_eq!(r.state().stack.len(), 1, "the delayed return");
        resolve_all(&mut r);
        let expected = if blink { Zone::Battlefield } else { Zone::Hand };
        assert_eq!(r.state().objects[&zurgo].zone, expected);
    }
}

/// V7j. CR 603.7e + CR 113.7a: encore is activated from the graveyard, so its
/// delayed sacrifice comes from the card as it last existed there.
#[test]
fn the_delayed_sacrifice_of_encore_comes_from_the_graveyard_card() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let rod = rod(&mut s, P0);
        let mycosynth = artifact.then(|| {
            s.add_artifact_from_oracle(P0, "Encroaching Mycosynth", ENCROACHING_MYCOSYNTH)
                .id()
        });
        let pilferer = s
            .add_creature_to_graveyard(P0, "Impulsive Pilferer", 1, 1)
            .from_oracle_text_with_keywords(&["Encore"], IMPULSIVE_PILFERER)
            .id();
        let disenchant = instant(&mut s, P1, "Disenchant", DISENCHANT);
        let mut r = started(s);
        let encore = r.state().objects[&pilferer]
            .abilities
            .iter()
            .position(|a| matches!(a.effect.as_ref(), Effect::Encore))
            .expect("encore ability");
        activate(&mut r, P0, pilferer, encore, None);
        resolve_all(&mut r);
        assert_eq!(has_type(&r, pilferer, CoreType::Artifact), artifact);
        if let Some(mycosynth) = mycosynth {
            cast(&mut r, P1, disenchant, mycosynth);
            resolve_all(&mut r);
        }
        assert_eq!(r.state().objects[&pilferer].zone, Zone::Exile);
        assert!(!has_type(&r, pilferer, CoreType::Artifact));
        let token = token_named(&r, "Impulsive Pilferer");
        r.advance_to_combat();
        r.declare_attackers(&[(token, AttackTarget::Player(P1))])
            .expect("attack");
        drive(&mut r, &[], |r| r.state().phase == Phase::End);
        assert_eq!(r.state().stack.len(), 1, "the delayed sacrifice");

        assert_copier_offered(&r, tawnos, rod, top(&r), artifact);
        resolve_top(&mut r);
        assert!(!r.state().battlefield.contains(&token));
    }
}

/// V7k. CR 603.7e + CR 113.7a: Feather's delayed return comes from Feather, as
/// she last existed on the battlefield.
#[test]
fn the_delayed_return_of_feather_comes_from_feather() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let feather = creature(&mut s, P0, "Feather, the Redeemed", FEATHER)
            .as_legendary()
            .id();
        let growth = instant(&mut s, P0, "Giant Growth", GIANT_GROWTH);
        let murder = instant(&mut s, P1, "Murder", MURDER);
        let mut r = started(s);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(feather));
            resolve_all(&mut r);
        }
        assert_eq!(has_type(&r, feather, CoreType::Artifact), artifact);
        let growth_cast = cast_action(&r, growth);
        hand_to(&mut r, P0);
        r.act(growth_cast).expect("cast Giant Growth");
        r.act(GameAction::ChooseTarget {
            target: on(transmuter),
        })
        .expect("target");
        resolve_all(&mut r);
        assert_eq!(r.state().objects[&growth].zone, Zone::Exile);
        cast(&mut r, P1, murder, feather);
        resolve_all(&mut r);
        assert_eq!(r.state().objects[&feather].zone, Zone::Graveyard);
        drive(&mut r, &[], |r| r.state().phase == Phase::End);
        assert_eq!(r.state().stack.len(), 1, "the delayed return");

        assert_copier_offered(&r, tawnos, rod, top(&r), artifact);
        resolve_top(&mut r);
        assert_eq!(r.state().objects[&growth].zone, Zone::Hand);
    }
}

/// V7l. CR 603.7f + CR 113.7a: rebound is a static ability of the spell, so the
/// spell is the source of the delayed cast. Moonlace changed the spell, not the
/// card it became, and that card is still found (CR 702.88a).
#[test]
fn the_delayed_cast_of_rebound_comes_from_the_spell() {
    for colorless in [true, false] {
        let mut s = main_phase();
        let archaic = archaic(&mut s, P0);
        let rod = rod(&mut s, P0);
        let cache = s
            .add_spell_to_hand(P0, "Survival Cache", false)
            .from_oracle_text_with_keywords(&["Rebound"], SURVIVAL_CACHE)
            .with_mana_cost(ManaCost::generic(3))
            .with_color(vec![ManaColor::White])
            .id();
        let moonlace = instant(&mut s, P0, "Moonlace", MOONLACE);
        let mut r = started(s);
        let cache_cast = cast_action(&r, cache);
        take(&mut r, P0, cache_cast, None);
        if colorless {
            cast(&mut r, P0, moonlace, cache);
            resolve_top(&mut r);
        }
        assert_eq!(r.state().objects[&cache].color.is_empty(), colorless);
        resolve_all(&mut r);
        assert_eq!(r.state().objects[&cache].zone, Zone::Exile);
        assert!(!r.state().objects[&cache].color.is_empty());
        assert_eq!(r.life(P0), 22);
        drive(&mut r, &[], |r| {
            r.state().phase == Phase::Upkeep && r.state().active_player == P0
        });
        assert_eq!(r.state().stack.len(), 1, "the rebound ability");

        assert_copier_offered(&r, archaic, rod, top(&r), colorless);
        drive(&mut r, &[], |r| r.state().stack.is_empty());
        assert_eq!(r.life(P0), 24, "the card was cast again");
    }
}

/// V7m. CR 603.7d + CR 702.50a: an epic spell is the source of its delayed
/// ability for the rest of the game, as it was when it resolved, and so is a
/// copy of one, which has ceased to exist.
#[test]
fn the_delayed_copy_of_epic_comes_from_the_spell() {
    for colorless in [true, false] {
        let mut s = main_phase();
        let archaic = archaic(&mut s, P0);
        let rod = rod(&mut s, P0);
        s.with_cards_in_hand(P0, &["Plains"]);
        let swarm = s
            .add_spell_to_hand(P0, "Endless Swarm", false)
            .from_oracle_text_with_keywords(&["Epic"], ENDLESS_SWARM)
            .with_mana_cost(ManaCost::generic(8))
            .with_color(vec![ManaColor::Green])
            .id();
        let moonlace = instant(&mut s, P0, "Moonlace", MOONLACE);
        let twincast = instant(&mut s, P0, "Twincast", TWINCAST);
        let wave = instant(&mut s, P1, "Dissonant Wave", DISSONANT_WAVE);
        let mut r = started(s);
        let swarm_cast = cast_action(&r, swarm);
        take(&mut r, P0, swarm_cast, None);
        cast(&mut r, P0, twincast, swarm);
        resolve_top(&mut r);
        assert_eq!(r.state().stack.len(), 2, "the spell and its copy");
        let copy = top(&r);
        assert_ne!(copy, swarm);
        if colorless {
            cast(&mut r, P0, moonlace, swarm);
            resolve_top(&mut r);
        }
        resolve_all(&mut r);
        assert!(!r.state().objects.contains_key(&copy));
        assert!(!r.state().objects[&swarm].color.is_empty());
        drive(&mut r, &[], |r| {
            r.state().phase == Phase::Upkeep && r.state().active_player == P0
        });
        assert_eq!(r.state().stack.len(), 2, "both epic abilities");

        let of_spell = entry_of(&r, swarm);
        let of_copy = entry_of(&r, copy);
        assert_copier_offered(&r, archaic, rod, of_spell, colorless);
        assert_copier_offered(&r, archaic, rod, of_copy, false);
        assert_eq!(
            offered(&r, P1, cast_action(&r, wave)),
            sorted([of_spell, of_copy])
        );
        let snakes = |r: &GameRunner| r.battlefield_count(P0);
        let before = snakes(&r);
        resolve_all(&mut r);
        assert!(snakes(&r) > before, "the spell was copied");
    }
}

// ---------------------------------------------------------------------------
// Triggered abilities whose source leaves before they are put on the stack
// ---------------------------------------------------------------------------

/// V19. CR 113.7a + CR 603.3: a keyword's triggered ability waits until
/// state-based actions are done, and its source can die to them. It is judged as
/// it last existed, not as the card in the graveyard.
#[test]
fn a_source_that_died_before_its_attack_trigger_was_placed() {
    // The Castle's bonus ends as the creature is tapped to attack.
    let cases = [
        (
            "Firebending Student",
            1,
            2,
            FIREBENDING_STUDENT,
            "Firebending",
        ),
        ("Rot-Curse Rakshasa", 5, 5, ROT_CURSE_RAKSHASA, "Decayed"),
    ];
    for (name, power, toughness, text, keyword) in cases {
        for artifact in [true, false] {
            let mut s = main_phase();
            let tawnos = tawnos(&mut s, P0);
            let echo = echo(&mut s, P0);
            let transmuter = transmuter(&mut s, P0);
            let rod = rod(&mut s, P0);
            s.add_enchantment_from_oracle(P0, "Castle", CASTLE);
            let attacker = s
                .add_creature(P0, name, power, toughness)
                .from_oracle_text_with_keywords(&[keyword], text)
                .id();
            let bolt = instant(&mut s, P1, "Lightning Bolt", LIGHTNING_BOLT);
            let shock = instant(&mut s, P1, "Shock", SHOCK);
            let mut r = started(s);
            if artifact {
                activate(&mut r, P0, transmuter, 0, on(attacker));
                resolve_all(&mut r);
            }
            cast(&mut r, P1, shock, attacker);
            resolve_all(&mut r);
            if toughness > 2 {
                cast(&mut r, P1, bolt, attacker);
                resolve_all(&mut r);
            }
            assert_eq!(r.state().objects[&attacker].zone, Zone::Battlefield);
            r.advance_to_combat();
            r.declare_attackers(&[(attacker, AttackTarget::Player(P1))])
                .expect("attack");
            order_triggers(&mut r);
            assert_eq!(r.state().objects[&attacker].zone, Zone::Graveyard);
            assert!(!has_type(&r, attacker, CoreType::Artifact));

            let trigger = entry_of(&r, attacker);
            assert_copier_offered(&r, tawnos, rod, trigger, artifact);
            fill_mana(&mut r);
            assert_eq!(offered(&r, P0, copy_action(&r, echo)), [trigger], "{name}");
        }
    }
}

/// V19b. The same for prowess: the sacrifice that pays for the spell removes the
/// bonus that kept the creature alive.
#[test]
fn a_source_that_died_before_its_prowess_was_placed() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let marshal = creature(&mut s, P0, "Benalish Marshal", BENALISH_MARSHAL).id();
        let swiftspear = s
            .add_creature(P0, "Monastery Swiftspear", 1, 2)
            .from_oracle_text_with_keywords(&["Haste", "Prowess"], MONASTERY_SWIFTSPEAR)
            .id();
        let dispute = s
            .add_spell_to_hand_from_oracle(P0, "Deadly Dispute", true, DEADLY_DISPUTE)
            .with_mana_cost(ManaCost::zero())
            .id();
        let shock = instant(&mut s, P1, "Shock", SHOCK);
        let mut r = started(s);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(swiftspear));
            resolve_all(&mut r);
        }
        cast(&mut r, P1, shock, swiftspear);
        resolve_all(&mut r);
        assert_eq!(r.state().objects[&swiftspear].zone, Zone::Battlefield);
        hand_to(&mut r, P0);
        r.cast(dispute).sacrifice_with(&[marshal]).commit();
        assert_eq!(r.state().objects[&marshal].zone, Zone::Graveyard);
        assert_eq!(r.state().objects[&swiftspear].zone, Zone::Graveyard);

        let prowess = entry_of(&r, swiftspear);
        assert_copier_offered(&r, tawnos, rod, prowess, artifact);
    }
}

/// V19c. The same for ward (CR 702.21a): the opponent's own Lord of Atlantis kept
/// the creature alive until it was sacrificed for the spell that targeted it.
#[test]
fn a_source_that_died_before_its_ward_was_placed() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let transmuter = transmuter(&mut s, P0);
        let rod = rod(&mut s, P0);
        let adrix = s
            .add_creature(P0, "Adrix and Nev, Twincasters", 2, 2)
            .as_legendary()
            .with_subtypes(vec!["Merfolk", "Wizard"])
            .from_oracle_text_with_keywords(&["Ward"], ADRIX_AND_NEV)
            .id();
        let lord = s
            .add_creature_from_oracle(P1, "Lord of Atlantis", 2, 2, LORD_OF_ATLANTIS)
            .with_subtypes(vec!["Merfolk"])
            .id();
        let splinters = s
            .add_spell_to_hand_from_oracle(P1, "Bone Splinters", false, BONE_SPLINTERS)
            .with_mana_cost(ManaCost::zero())
            .id();
        let shock = instant(&mut s, P0, "Shock", SHOCK);
        let mut r = started(s);
        cast(&mut r, P0, shock, adrix);
        resolve_all(&mut r);
        if artifact {
            activate(&mut r, P0, transmuter, 0, on(adrix));
            resolve_all(&mut r);
        }
        assert_eq!(r.state().objects[&adrix].zone, Zone::Battlefield);
        {
            let state = r.state_mut();
            state.active_player = P1;
            state.priority_player = P1;
            state.waiting_for = WaitingFor::Priority { player: P1 };
        }
        r.cast(splinters)
            .target_object(adrix)
            .sacrifice_with(&[lord])
            .commit();
        assert_eq!(r.state().objects[&lord].zone, Zone::Graveyard);
        assert_eq!(r.state().objects[&adrix].zone, Zone::Graveyard);

        let ward = entry_of(&r, adrix);
        assert_copier_offered(&r, tawnos, rod, ward, artifact);
    }
}

/// V19d. The same for ravenous (CR 702.156a): Solemnity keeps the counters off, so
/// the creature dies as it enters. Under Mycosynth Lattice it was an artifact.
#[test]
fn a_source_that_died_before_its_ravenous_was_placed() {
    for artifact in [true, false] {
        let mut s = main_phase();
        let tawnos = tawnos(&mut s, P0);
        let rod = rod(&mut s, P0);
        s.add_enchantment_from_oracle(P0, "Solemnity", SOLEMNITY);
        if artifact {
            s.add_artifact_from_oracle(P0, "Mycosynth Lattice", MYCOSYNTH_LATTICE);
        }
        let aberrant = s
            .add_creature_to_hand(P0, "Aberrant", 0, 0)
            .from_oracle_text_with_keywords(&["Ravenous", "Trample"], ABERRANT)
            .with_mana_cost(ManaCost::Cost {
                shards: vec![ManaCostShard::X, ManaCostShard::Green],
                generic: 1,
            })
            .id();
        let mut r = started(s);
        r.cast(aberrant).x(5).commit();
        drive(&mut r, &[], |r| {
            r.state().objects[&aberrant].zone == Zone::Graveyard
        });
        assert!(!has_type(&r, aberrant, CoreType::Artifact));

        let draw = entry_of(&r, aberrant);
        assert_copier_offered(&r, tawnos, rod, draw, artifact);
    }
}

/// V19e. CR 603.12 + CR 113.7a: a spell's reflexive ability is put on the stack
/// once the spell has left it, and still comes from the spell.
#[test]
fn a_reflexive_ability_comes_from_the_spell_that_created_it() {
    for colorless in [true, false] {
        let mut s = main_phase();
        let archaic = archaic(&mut s, P0);
        let rod = rod(&mut s, P0);
        let lithobraking = s
            .add_spell_to_hand_from_oracle(P0, "Lithobraking", true, LITHOBRAKING)
            .with_mana_cost(ManaCost::zero())
            .with_color(vec![ManaColor::Red])
            .id();
        let moonlace = instant(&mut s, P0, "Moonlace", MOONLACE);
        let mut r = started(s);
        let lithobraking_cast = cast_action(&r, lithobraking);
        take(&mut r, P0, lithobraking_cast, None);
        if colorless {
            cast(&mut r, P0, moonlace, lithobraking);
            resolve_top(&mut r);
        }
        for _ in 0..12 {
            let action = match &r.state().waiting_for {
                WaitingFor::Priority { .. }
                    if r.state().objects[&lithobraking].zone == Zone::Graveyard =>
                {
                    break
                }
                WaitingFor::Priority { .. } => GameAction::PassPriority,
                WaitingFor::OptionalEffectChoice { .. } => {
                    GameAction::DecideOptionalEffect { accept: true }
                }
                _ => GameAction::SelectCards {
                    cards: vec![token_named(&r, "Lander")],
                },
            };
            r.act(action).expect("resolve Lithobraking");
        }
        assert!(!r.state().objects[&lithobraking].color.is_empty());

        let damage = entry_of(&r, lithobraking);
        assert_copier_offered(&r, archaic, rod, damage, colorless);
    }
}

/// V19f. CR 603.7e + CR 704.5d: "when you spend this mana" comes from the object
/// that made the mana, here a token destroyed while the mana was unspent.
#[test]
fn a_mana_trigger_keeps_a_destroyed_token_as_its_source() {
    let mut s = main_phase();
    let tawnos = tawnos(&mut s, P0);
    let rod = rod(&mut s, P0);
    s.add_artifact_from_oracle(P0, "Mirrorworks", MIRRORWORKS);
    let orb = s
        .add_artifact_to_hand_from_oracle(P0, "Lapis Orb of Dragonkind", LAPIS_ORB)
        .with_mana_cost(ManaCost::zero())
        .id();
    let hatchling = s
        .add_creature_to_hand_from_oracle(P0, "Dragon Hatchling", 0, 1, DRAGON_HATCHLING)
        .with_subtypes(vec!["Dragon"])
        .with_mana_cost(ManaCost::Cost {
            shards: vec![ManaCostShard::Red],
            generic: 1,
        })
        .id();
    let disenchant = instant(&mut s, P1, "Disenchant", DISENCHANT);
    let mut r = started(s);
    let orb_cast = cast_action(&r, orb);
    take(&mut r, P0, orb_cast, None);
    drive(&mut r, &[], |r| r.state().stack.is_empty());
    let token = token_named(&r, "Lapis Orb of Dragonkind");
    // One red mana, and the token's blue mana.
    let red = ManaUnit::new(ManaType::Red, ObjectId(0), false, vec![]);
    r.state_mut().players[0].mana_pool = ManaPool::from_units([red]);
    r.act(activation(token, 0)).expect("tap the token for mana");
    cast(&mut r, P1, disenchant, token);
    resolve_all(&mut r);
    assert!(!r.state().objects.contains_key(&token));
    hand_to(&mut r, P0);
    let hatchling_cast = cast_action(&r, hatchling);
    r.act(hatchling_cast).expect("cast the Dragon");
    assert_eq!(r.state().stack.len(), 2, "the Dragon and the scry");

    let scry = entry_of(&r, token);
    assert_copier_offered(&r, tawnos, rod, scry, true);
}

/// V20. A one-time boon is an ability with no source (Alchemy; no CR entry), so
/// the creature that created it is not one.
#[test]
fn a_one_time_boon_has_no_source() {
    let mut s = main_phase();
    let echo = echo(&mut s, P0);
    let pyro = pyromancer(&mut s, P0);
    let pup = s
        .add_creature_to_hand_from_oracle(P0, "Tenacious Pup", 1, 2, TENACIOUS_PUP)
        .with_mana_cost(ManaCost::zero())
        .id();
    let rager = s
        .add_creature_to_hand_from_oracle(P0, "Phyrexian Rager", 2, 2, PHYREXIAN_RAGER)
        .with_mana_cost(ManaCost::zero())
        .id();
    let mut r = started(s);
    let pup_cast = cast_action(&r, pup);
    take(&mut r, P0, pup_cast, None);
    resolve_all(&mut r);
    let rager_cast = cast_action(&r, rager);
    hand_to(&mut r, P0);
    r.act(rager_cast).expect("cast a creature spell");
    assert_eq!(r.state().stack.len(), 2, "the spell and the boon's ability");
    assert_ne!(top(&r), rager);
    let pyro_ability = activate(&mut r, P0, pyro, 0, at(P1));

    assert_eq!(offered(&r, P0, copy_action(&r, echo)), [pyro_ability]);
}

// ---------------------------------------------------------------------------
// Sources that are not permanents or cards, and abilities with no source
// ---------------------------------------------------------------------------

/// V11a. CR 114.3: an emblem is a colorless source.
#[test]
fn an_emblem_is_a_colorless_source() {
    let mut s = main_phase();
    let archaic = archaic(&mut s, P0);
    let arena = arena(&mut s, P0);
    let chandra = s
        .add_planeswalker_from_oracle(P1, "Chandra, Awakened Inferno", "Chandra", 6, CHANDRA)
        .id();
    let mut r = started(s);
    {
        let state = r.state_mut();
        state.active_player = P1;
        state.priority_player = P1;
        state.waiting_for = WaitingFor::Priority { player: P1 };
    }
    activate(&mut r, P1, chandra, 0, None);
    resolve_all(&mut r);
    r.advance_to_upkeep();
    order_triggers(&mut r);
    assert_eq!(r.state().active_player, P0);
    fill_mana(&mut r);
    assert_eq!(r.state().stack.len(), 2);
    let arena_trigger = entry_of(&r, arena);
    let emblem_trigger = r
        .state()
        .stack
        .iter()
        .find(|entry| entry.id != arena_trigger)
        .expect("emblem trigger")
        .id;

    assert_eq!(offered(&r, P0, copy_action(&r, archaic)), [emblem_trigger]);
}

/// V11b. CR 309.4c: a room ability's source is a dungeon card, which is colorless
/// and neither a creature nor an artifact.
#[test]
fn a_room_ability_comes_from_its_dungeon_card() {
    let mut s = main_phase();
    let archaic = archaic(&mut s, P0);
    let tawnos = tawnos(&mut s, P0);
    let dungeoneer = s
        .add_creature_to_hand_from_oracle(P0, "Veteran Dungeoneer", 3, 4, VETERAN_DUNGEONEER)
        .with_mana_cost(ManaCost::zero())
        .id();
    let wave = instant(&mut s, P1, "Dissonant Wave", DISSONANT_WAVE);
    let rod = rod(&mut s, P0);
    let mut r = started(s);
    let dungeoneer_cast = cast_action(&r, dungeoneer);
    take(&mut r, P0, dungeoneer_cast, None);
    resolve_top(&mut r);
    while !matches!(r.state().waiting_for, WaitingFor::ChooseDungeon { .. }) {
        r.act(GameAction::PassPriority).expect("resolve venture");
    }
    r.act(GameAction::ChooseDungeon {
        dungeon: DungeonId::LostMineOfPhandelver,
    })
    .expect("choose dungeon");
    assert_eq!(r.state().stack.len(), 1);
    let room = r.state().stack.back().expect("room ability").id;

    assert_eq!(offered(&r, P0, copy_action(&r, archaic)), [room]);
    assert_eq!(offered(&r, P1, cast_action(&r, wave)), [room]);
    let mut with_rod = GameRunner::from_state(r.state().clone());
    let rod_ability = activate(&mut with_rod, P0, rod, 0, at(P1));
    assert_eq!(
        offered(&with_rod, P0, copy_action(&with_rod, tawnos)),
        [rod_ability]
    );

    let mut copied = GameRunner::from_state(r.state().clone());
    let copy = copy_action(&copied, archaic);
    take(&mut copied, P0, copy, on(room));
    resolve_top(&mut copied);
    while answer_prompt(&mut copied) {}
    assert_eq!(copied.state().stack.len(), 2, "the room ability and a copy");

    cast(&mut r, P1, wave, room);
    resolve_top(&mut r);
    assert!(r.state().stack.is_empty(), "the room ability is countered");
}

/// V11c (i). CR 726.2: the monarch's draw has no source, so it is not an ability
/// from a colorless source.
#[test]
fn the_monarch_draw_has_no_source() {
    let mut s = main_phase();
    let archaic = archaic(&mut s, P0);
    let rod = rod(&mut s, P0);
    // Past combat, so that the advance meets no attack declaration.
    s.at_phase(Phase::PostCombatMain);
    let mut r = s.build();
    r.state_mut().monarch = Some(P0);
    r.advance_to_end_step();
    assert_eq!(r.state().phase, Phase::End);
    fill_mana(&mut r);
    assert_eq!(r.state().stack.len(), 1, "the monarch trigger");
    let rod_ability = activate(&mut r, P0, rod, 0, at(P1));
    assert_eq!(offered(&r, P0, copy_action(&r, archaic)), [rod_ability]);
}

/// V11c (ii). CR 726.2 + CR 727.2: the abilities that move the monarchy and the
/// initiative on combat damage have no source; the artifact creature that dealt
/// the damage is not it.
#[test]
fn taking_the_monarchy_or_initiative_by_combat_damage_has_no_source() {
    for initiative in [false, true] {
        let mut s = main_phase();
        let hulk = s
            .add_creature_from_oracle(P0, "Glassdust Hulk", 3, 4, GLASSDUST_HULK)
            .as_artifact_creature()
            .id();
        let rod = rod(&mut s, P1);
        let slime = s
            .add_creature_to_hand_from_oracle(P1, "Green Slime", 2, 2, GREEN_SLIME)
            .with_mana_cost(ManaCost::zero())
            .id();
        let mut r = s.build();
        if initiative {
            r.state_mut().initiative = Some(P1);
        } else {
            r.state_mut().monarch = Some(P1);
        }
        r.advance_to_combat();
        r.declare_attackers(&[(hulk, AttackTarget::Player(P1))])
            .expect("attack");
        for _ in 0..12 {
            if !r.state().stack.is_empty() {
                break;
            }
            if matches!(r.state().waiting_for, WaitingFor::DeclareBlockers { .. }) {
                r.declare_blockers(&[]).expect("no blocks");
            } else {
                r.act(GameAction::PassPriority).expect("pass");
            }
        }
        assert_eq!(r.life(P1), 17);
        assert_eq!(r.state().stack.len(), 1, "the inherent trigger");
        fill_mana(&mut r);

        let rod_ability = activate(&mut r, P1, rod, 0, at(P0));
        let slime_cast = cast_action(&r, slime);
        take(&mut r, P1, slime_cast, None);
        // The Slime resolves and its trigger takes its place on the stack.
        for _ in 0..4 {
            if r.state().objects[&slime].zone == Zone::Battlefield {
                break;
            }
            r.act(GameAction::PassPriority).expect("pass");
        }
        assert_eq!(current_offer(&r), [rod_ability]);
        assert_eq!(r.state().stack.back().unwrap().source_id, slime);
    }
}

/// V11c (iii). CR 727.2 + CR 727.4: taking the initiative from a player who left
/// also triggers an ability with no source, unlike a room ability.
#[test]
fn venturing_for_an_inherited_initiative_has_no_source() {
    let mut s = GameScenario::new_n_player(3, 42);
    s.at_phase(Phase::PreCombatMain);
    let archaic = archaic(&mut s, P0);
    let rod = rod(&mut s, P0);
    let mut r = started(s);
    r.state_mut().initiative = Some(P2);
    r.act(GameAction::Concede { player_id: P2 })
        .expect("concede");
    assert_eq!(r.state().initiative, Some(P0));
    assert_eq!(r.state().stack.len(), 1, "the venture trigger");
    assert_eq!(r.state().stack[0].controller, P0);
    let rod_ability = activate(&mut r, P0, rod, 0, at(P1));
    assert_eq!(offered(&r, P0, copy_action(&r, archaic)), [rod_ability]);
}

// ---------------------------------------------------------------------------
// Commanders
// ---------------------------------------------------------------------------

/// V17. The Peregrine Dynamo: "another legendary source that's not a commander",
/// for sources on the battlefield and for ones that left it (CR 903.3).
#[test]
fn another_legendary_noncommander_source() {
    let mut s = main_phase();
    let dynamo = creature(&mut s, P0, "The Peregrine Dynamo", PEREGRINE_DYNAMO)
        .as_artifact_creature()
        .as_legendary()
        .id();
    let kamahl = creature(&mut s, P0, "Kamahl, Pit Fighter", KAMAHL)
        .as_legendary()
        .id();
    let kumano = creature(&mut s, P0, "Kumano, Master Yamabushi", KUMANO)
        .as_legendary()
        .commander()
        .id();
    let pyro = pyromancer(&mut s, P0);
    let seeker = creature(&mut s, P0, "Seeker of Skybreak", SEEKER_OF_SKYBREAK).id();
    let shift_kamahl = instant(&mut s, P0, "Cloudshift", CLOUDSHIFT);
    let shift_kumano = instant(&mut s, P0, "Cloudshift", CLOUDSHIFT);
    let mut r = started(s);
    let kamahl_ability = activate(&mut r, P0, kamahl, 0, at(P1));
    activate(&mut r, P0, kumano, 0, at(P1));
    activate(&mut r, P0, pyro, 0, at(P1));
    let copy = copy_action(&r, dynamo);
    take(&mut r, P0, copy.clone(), on(kamahl_ability));
    activate(&mut r, P0, seeker, 0, on(dynamo));
    resolve_top(&mut r);
    assert!(!r.state().objects[&dynamo].tapped);
    assert_eq!(r.state().stack.len(), 4);
    assert_eq!(offered(&r, P0, copy.clone()), [kamahl_ability]);

    for (spell, target) in [(shift_kamahl, kamahl), (shift_kumano, kumano)] {
        let before = r.state().objects[&target].incarnation;
        cast(&mut r, P0, spell, target);
        resolve_top(&mut r);
        assert_eq!(r.state().objects[&target].zone, Zone::Battlefield);
        assert_ne!(r.state().objects[&target].incarnation, before);
    }
    assert!(r.state().objects[&kumano].is_commander);
    assert_eq!(offered(&r, P0, copy.clone()), [kamahl_ability]);

    take(&mut r, P0, copy, on(kamahl_ability));
    resolve_top(&mut r);
    while answer_prompt(&mut r) {}
    assert_eq!(r.state().stack.len(), 5, "one copy is created");
}

/// V18. CR 903.3: a creature that died is still a commander. Sauron reads the
/// departed object through the same record.
#[test]
fn a_departed_commander_is_still_a_commander() {
    for commander in [true, false] {
        let mut s = main_phase();
        creature(&mut s, P0, "Sauron, Lord of the Rings", SAURON).as_legendary();
        let mut victim = creature(&mut s, P1, "Kamahl, Pit Fighter", KAMAHL);
        victim.as_legendary();
        if commander {
            victim.commander();
        }
        let victim = victim.id();
        let murder = instant(&mut s, P0, "Murder", MURDER);
        let mut r = started(s);
        cast(&mut r, P0, murder, victim);
        for _ in 0..16 {
            let action = match &r.state().waiting_for {
                WaitingFor::Priority { .. } if r.state().stack.is_empty() => break,
                WaitingFor::Priority { .. } => GameAction::PassPriority,
                WaitingFor::ChooseRingBearer { candidates, .. } => GameAction::ChooseRingBearer {
                    target: candidates[0],
                },
                // CR 903.9a: leave the commander in the graveyard.
                WaitingFor::CommanderZoneChoice { .. } => {
                    GameAction::DecideOptionalEffect { accept: false }
                }
                other => panic!("unexpected prompt {other:?}"),
            };
            r.act(action).expect("advance");
        }
        assert_eq!(r.state().objects[&victim].zone, Zone::Graveyard);
        assert_eq!(
            r.state().ring_level.get(&P0).copied().unwrap_or(0),
            u8::from(commander)
        );
    }
}
