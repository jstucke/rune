use super::*;
use crate::print::{PrintPrepared, PrintRequest};
use std::sync::Arc;
use crate::{Cx, El, Env, Runtime, el};

#[test]
fn addresses_are_kept_as_the_portal_checks_them() {
    for ok in ["a@b", "first.last+tag@example.co.uk", "o'neil@x-y.org", "a@b.c"] {
        assert!(is_valid_address(ok), "{ok}");
    }
    for bad in ["", "ab", "@b.com", "a@", "a@b..c", "a@-b.com", "a@b-.com", "a b@c.com", "a@b@c", "ä@b.com", "a@b_c.com"] {
        assert!(!is_valid_address(bad), "{bad}");
    }
    assert!(!is_valid_address(&format!("a@{}.com", "x".repeat(64))), "a label over 63 characters");
    let list = [" a@b.com ".to_string(), "nobody".into(), String::new(), "c@d.org".into()];
    assert_eq!(valid_addresses(&list), ["a@b.com", "c@d.org"]);
}

#[test]
fn the_subject_is_one_line_of_at_most_200_characters() {
    assert_eq!(one_line_subject("Trip\non 1.2.\r\tBerlin"), "Trip on 1.2.  Berlin");
    let long = "ä".repeat(250);
    assert_eq!(one_line_subject(&long).chars().count(), SUBJECT_LIMIT);
}

#[derive(Default)]
struct Doc { answers: Vec<EmailComposed> }

fn message() -> EmailMessage {
    EmailMessage { subject: "Trip".into(), body: "See attached".into(), attachments: vec!["/tmp/form.pdf".into()], ..Default::default() }
}

fn doc(_: &Doc, _: &mut Cx<Doc>) -> El {
    el().key("send").size(80.0, 20.0).on_press_tx(|_: &mut Doc, tx: &mut Tx| {
        tx.compose_email(message(), |s: &mut Doc, composed, _| s.answers.push(composed));
    })
}

fn press(rt: &mut Runtime<Doc>, t: f64) {
    rt.pointer_down(10.0, 10.0);
    rt.pointer_up(10.0, 10.0);
    rt.frame(t);
}

#[test]
fn the_answer_runs_the_callback_on_the_next_frame() {
    let mut rt = Runtime::new(Doc::default(), doc, (200.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    press(&mut rt, 1.0 / 60.0);
    assert_eq!(rt.print_request(), Some(PrintRequest::Email(&message())));
    assert!(rt.resolve_print_dialog(PrintPrepared::Cancelled).is_err(), "an email isn't a print dialog");
    rt.resolve_email(EmailComposed::Opened).unwrap();
    assert!(rt.print_request().is_none() && rt.state.answers.is_empty(), "the answer waits for a frame");
    rt.frame(2.0 / 60.0);
    assert_eq!(rt.state.answers, [EmailComposed::Opened]);
    assert!(rt.resolve_email(EmailComposed::Opened).is_err(), "nothing is open now");
}

#[test]
fn a_second_request_while_one_is_open_is_refused() {
    let mut rt = Runtime::new(Doc::default(), doc, (200.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    press(&mut rt, 1.0 / 60.0);
    press(&mut rt, 2.0 / 60.0);
    rt.frame(3.0 / 60.0);
    assert_eq!(rt.state.answers, [EmailComposed::Unavailable("an email is being composed".into())]);
    assert_eq!(rt.print_request(), Some(PrintRequest::Email(&message())), "the first one stays open");
}

#[test]
fn reasons_shared_with_printing_say_email() {
    let step = Step::Email(Arc::new(message()));
    let PrintAnswer::Emailed(EmailComposed::Unavailable(why)) = step.refused_host("cannot print while the window is hidden") else { panic!() };
    assert_eq!(why, "cannot email while the window is hidden");
    let PrintAnswer::Emailed(EmailComposed::Unavailable(why)) = step.refused_host("printing isn't available on this platform") else { panic!() };
    assert_eq!(why, "email isn't available on this platform");
    let print = Step::Prepare(Arc::new(crate::print::PrintOptions::default()));
    let PrintAnswer::Prepared(PrintPrepared::Unavailable(why)) = print.refused_host("overlays cannot print") else { panic!() };
    assert_eq!(why, "overlays cannot print");
}
