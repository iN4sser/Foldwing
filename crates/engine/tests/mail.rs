//! Two computers, one mailbox, and a real IMAP server between them.
#![cfg(target_os = "linux")]
use foldwing_engine::{now, testing::*};
use foldwing_shared::*;
use std::time::Duration;

/// Waits until it is true. Mail takes its time.
macro_rules! until {
    ($what:expr) => {{
        eprintln!("{} waits", line!());
        let mut ok = false;
        for _ in 0..150 {
            if $what {
                ok = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(ok, "never happened: {}", stringify!($what));
    }};
}
fn mail(id: &str, from: &str, subject: &str, ago: i64, more: &str, body: &str) -> String {
    let d = chrono::DateTime::from_timestamp(now() - ago, 0).unwrap().to_rfc2822();
    format!("From: {from}\nTo: Alice <alice@foldwing.test>\nSubject: {subject}\nMessage-ID: <{id}@test>\nDate: {d}\nMIME-Version: 1.0\n{more}\n{body}")
}
const HTML: &str = "Content-Type: text/html; charset=utf-8\n";

#[tokio::test(flavor = "multi_thread")]
async fn two_computers_one_mailbox() {
    let dir = tempfile::Builder::new().prefix("foldwing").disable_cleanup(std::env::var("KEEP").is_ok()).tempdir().unwrap();
    let Some(house) = Mailhouse::open(&dir.path().join("house")) else { return eprintln!("Dovecot is not installed, skipped") };
    house.deliver("alice", &mail("m1", "Sara <sara@else.test>", "=?utf-8?B?2KfZhNiq2YLYsdmK2LEg2KfZhNi02YfYsdmK?=", 9000, "Content-Type: text/plain; charset=utf-8\n", "السلام عليكم، مرفق لكِ التَّقرير الأخير."));
    house.deliver("alice", &mail("m2", "Shop <no-reply@shop.test>", "Your order 1234 has shipped", 8000, "List-Unsubscribe: <mailto:off@foldwing.test?subject=off>\n", "On its way."));
    house.deliver("alice", &mail("m3", "Weekly <news@weekly.test>", "This week", 7000, &format!("List-Unsubscribe: <https://x.test/u>\n{HTML}"), "<style>body{color:red;background:url(http://t.test/a)}</style><script>alert(1)</script><p onclick='x()'>Hello <img src=\"http://t.test/open.gif\" width=\"1\" height=\"1\"><img src=\"https://t.test/big.png\"></p><a href=\"http://evil.test/login\">www.mybank.com</a>"));
    house.deliver("alice", &mail("m4", "Omar <omar@else.test>", "Lunch", 6000, "", "Shall we eat?"));
    house.deliver("alice", &mail("m5", "Omar <omar@else.test>", "Re: Lunch", 5000, "In-Reply-To: <m4@test>\n", "Today?"));
    house.folder("alice", "Archive");
    house.folder("alice", "Work.2026");
    let d = Desk::new(&dir.path().join("one"));

    // A wrong password is named as such, and a good one opens the mailbox.
    let wrong = d.ask::<i64>(Ask::AddPassword { account: house.account("alice"), password: "stone".into() }).await;
    assert_eq!(wrong, Err("password".into()));
    let unsafe_ = Account { imap: Server { host: "mail.else.test".into(), port: 143, security: Security::Plain }, ..house.account("alice") };
    assert_eq!(d.ask::<i64>(Ask::AddPassword { account: unsafe_, password: "paper".into() }).await, Err("not-safe".into()));
    let alice = d.ask::<i64>(Ask::AddPassword { account: house.account("alice"), password: "paper".into() }).await.unwrap();
    until!(d.list(Place::Inbox, "").await.len() == 4);
    let all = d.list(Place::Inbox, "").await;
    assert_eq!(all.iter().map(|r| (r.subject.as_str(), r.count)).collect::<Vec<_>>(), [("Lunch", 2), ("This week", 1), ("Your order 1234 has shipped", 1), ("التقرير الشهري", 1)]);

    // The folders are the server's own, in their places.
    let s: Start = d.ask(Ask::Start).await.unwrap();
    let names: Vec<_> = tree(&s.folders).into_iter().map(|b| b.path.replace(NEST, "/")).collect();
    assert_eq!(names, ["INBOX", "Sent", "Archive", "Junk", "Trash", "Work", "Work/2026"]);
    let inbox = s.folders.iter().find(|f| f.role == Role::Inbox).unwrap();
    assert_eq!((d.list(Place::Folder(inbox.id), "").await.len(), inbox.unread), (4, 4));

    // Sorted into groups.
    let c: Counts = d.ask(Ask::Counts(Query::default())).await.unwrap();
    assert_eq!(c.groups, [2, 1, 1, 0]);

    // Search finds the text inside, however the Arabic is written.
    until!(d.list(Place::Everywhere, "التقرير").await.len() == 1 && d.list(Place::Everywhere, "الاخير").await.len() == 1);
    until!(d.list(Place::Everywhere, "from:omar eat").await.len() == 1);
    assert!(d.list(Place::Everywhere, "from:sara eat").await.is_empty());

    // Nothing in an email can run, load or pretend.
    let week = all[1].id;
    let t: Thread = d.ask(Ask::Open { thread: week, images: false, base: "pic:".into() }).await.unwrap();
    let l = &t.letters[0];
    assert!(!l.html.contains("script") && !l.html.contains("onclick") && !l.html.contains(" src=") && l.html.contains("data-warn=\"other\""), "{}", l.html);
    assert!(!l.css.contains("url(") && l.css.contains(".letter"), "{}", l.css);
    assert_eq!((l.trackers, l.hidden, l.paper, l.unsubscribe), (1, 1, true, true));

    // What happens here shows on the other computer.
    let two = Desk::new(&dir.path().join("two"));
    two.ask::<i64>(Ask::AddPassword { account: house.account("alice"), password: "paper".into() }).await.unwrap();
    until!(two.list(Place::Inbox, "").await.len() == 4);
    let lunch = all[0].id;
    let label: i64 = d.ask(Ask::SaveLabel(Label { id: 0, name: "عمل مهم".into(), color: "plum".into() })).await.unwrap();
    for act in [Act::Read(true), Act::Pin(true), Act::Label(label, true)] {
        d.ask::<()>(Ask::Act { threads: vec![lunch], act }).await.unwrap();
    }
    d.ask::<()>(Ask::Act { threads: vec![week], act: Act::Archive }).await.unwrap();
    d.ask::<()>(Ask::Act { threads: vec![all[2].id], act: Act::Trash }).await.unwrap();
    tokio::time::sleep(Duration::from_millis(800)).await;
    two.ask::<()>(Ask::SyncNow).await.unwrap();
    until!({ two.ask::<()>(Ask::SyncNow).await.unwrap(); two.list(Place::Inbox, "").await.len() == 2 });
    until!({ let r = &two.list(Place::Inbox, "lunch").await[0]; !r.unread && r.pinned && r.labels.len() == 1 });
    let s: Start = two.ask(Ask::Start).await.unwrap();
    assert_eq!(s.labels[0].name, "عمل مهم");
    assert!(d.list(Place::Archive, "").await.len() == 1 && d.list(Place::Trash, "").await.len() == 1);

    // Out of the archive again, and out of the bin for good.
    d.ask::<()>(Ask::Act { threads: vec![week], act: Act::Inbox }).await.unwrap();
    assert_eq!(d.list(Place::Inbox, "").await.len(), 3);
    until!(two.list(Place::Inbox, "").await.len() == 3);
    tokio::time::sleep(Duration::from_millis(500)).await;
    d.ask::<()>(Ask::Act { threads: vec![all[2].id], act: Act::Trash }).await.unwrap();
    until!(d.e.db().number("SELECT COUNT(*) FROM messages WHERE msgid = 'm2@test'", []).unwrap() == 0);

    // New mail comes by itself, rules act on it, and a notification tells.
    d.ask::<i64>(Ask::SaveRule(Rule { id: 0, part: Part::Subject, contains: "robot".into(), actions: vec![Act::Read(true), Act::Archive] })).await.unwrap();
    d.events.lock().unwrap().clear();
    house.deliver("alice", &mail("m6", "Robot <r@else.test>", "From a robot", 10, "", "beep"));
    house.deliver("alice", &mail("m7", "Omar <omar@else.test>", "Coffee", 5, "", "Now?"));
    until!(d.list(Place::Inbox, "").await.iter().any(|r| r.subject == "Coffee"));
    until!(d.list(Place::Archive, "robot").await.len() == 1);
    let told: Vec<_> = d.events.lock().unwrap().iter().filter_map(|e| if let Event::Notify(n) = e { Some((n.title.clone(), n.text.clone(), n.more.clone())) } else { None }).collect();
    assert_eq!(told, [("Omar".to_string(), "Coffee".to_string(), "Now?".to_string())]);

    // Writing: undo first, then really, with a file and a reminder, to somebody who answers.
    let file = dir.path().join("الخطة.pdf");
    std::fs::write(&file, b"%PDF-1").unwrap();
    let draft = Draft {
        account: alice,
        to: vec![Person { name: "Bob".into(), email: "bob@foldwing.test".into() }],
        bcc: vec![Person { name: "".into(), email: "carol@foldwing.test".into() }],
        subject: "خطة Plan".into(),
        html: "<p dir=\"auto\">مرحبا <b>Bob</b></p><img src=\"data:image/png;base64,iVBORw0KGgo=\"><script>x</script>".into(),
        files: vec![Upload { name: "الخطة.pdf".into(), path: file.display().to_string(), size: 6, file: None }],
        follow: 3,
        ..Default::default()
    };
    let id: i64 = d.ask(Ask::Send { draft: draft.clone(), at: 0 }).await.unwrap();
    let back: Draft = d.ask(Ask::Unsend(id)).await.unwrap();
    assert!(back.id > 0 && back.subject == draft.subject);
    d.ask::<i64>(Ask::Send { draft: back, at: now() }).await.unwrap();
    until!(d.list(Place::FollowUp, "").await.len() == 1);
    assert!(d.ask::<Vec<Draft>>(Ask::Drafts).await.unwrap().is_empty());
    let b = Desk::new(&dir.path().join("bob"));
    let bob = b.ask::<i64>(Ask::AddPassword { account: house.account("bob"), password: "paper".into() }).await.unwrap();
    until!(b.ask::<Vec<Attachment>>(Ask::Attachments { text: "الخطه".into(), sort: Sort::Documents, skip: 0 }).await.unwrap().len() == 1);
    let t = b.list(Place::Inbox, "").await[0].id;
    let t: Thread = b.ask(Ask::Open { thread: t, images: false, base: "pic:".into() }).await.unwrap();
    let l = &t.letters[0];
    assert!(l.html.contains("pic:cid/") && !l.html.contains("script") && l.cc.is_empty(), "{}", l.html);
    let raw = b.e.db().raw_of(l.id).unwrap().unwrap();
    assert!(!String::from_utf8_lossy(&raw).contains("carol"), "a blind copy must stay blind");
    let pic = l.html.split("pic:").nth(1).unwrap().split('"').next().unwrap();
    assert_eq!(b.e.picture(pic).await.unwrap().0, "image/png");
    let out = dir.path().join("saved.pdf");
    std::fs::write(&out, b.e.file(l.files[0].id).unwrap().1).unwrap();
    assert_eq!(std::fs::read(out).unwrap(), b"%PDF-1");
    b.ask::<i64>(Ask::Send { draft: Draft { account: bob, to: vec![l.from.clone()], subject: "Re: خطة Plan".into(), html: "ok".into(), answers: Some(l.id), ..Default::default() }, at: now() }).await.unwrap();
    until!(d.list(Place::Inbox, "plan").await.first().is_some_and(|r| r.count == 2));
    until!(d.list(Place::FollowUp, "").await.is_empty());
    // The server keeps one copy of what was sent, and both computers show it.
    until!(d.list(Place::Sent, "").await.len() == 1 && two.list(Place::Inbox, "plan").await.first().is_some_and(|r| r.count == 2) || { two.ask::<()>(Ask::SyncNow).await.unwrap(); false });

    // A wrong address comes back with the reason.
    d.ask::<i64>(Ask::Send { draft: Draft { account: alice, to: vec![Person { name: "".into(), email: "nobody@foldwing.test".into() }], ..Default::default() }, at: now() }).await.unwrap();
    until!(d.ask::<Vec<Outgoing>>(Ask::Outbox).await.unwrap().iter().any(|o| o.error == "refused-receiver"));

    // Snoozed mail leaves and comes back by itself.
    d.ask::<()>(Ask::Act { threads: vec![lunch], act: Act::Snooze(now() + 2) }).await.unwrap();
    assert!(!d.list(Place::Inbox, "").await.iter().any(|r| r.id == lunch) && d.list(Place::Snoozed, "").await.len() == 1);
    until!(d.list(Place::Inbox, "").await.first().is_some_and(|r| r.id == lunch));

    // Nothing of the password is in the files of the app.
    for f in std::fs::read_dir(dir.path().join("one")).unwrap().flatten() {
        let b = std::fs::read(f.path()).unwrap();
        assert!(!b.windows(5).any(|w| w == b"paper"), "{:?}", f.path());
    }
    d.ask::<()>(Ask::RemoveAccount(alice)).await.unwrap();
    assert_eq!(d.e.db().number("SELECT (SELECT COUNT(*) FROM messages) + (SELECT COUNT(*) FROM raw) + (SELECT COUNT(*) FROM words)", []).unwrap(), 0);
}
