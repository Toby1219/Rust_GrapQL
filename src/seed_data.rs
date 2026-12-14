// bring in chrono's current-time helper and Duration (used to build loan dates)
use chrono::{Duration, Utc};
// bring in the SeaORM types and traits we use (no PaginatorTrait: we clear tables instead of counting)
use sea_orm::{DatabaseConnection, DbErr, EntityTrait, Set};
// bring in the Uuid type that SeaORM re-exports
use sea_orm::prelude::Uuid;
// bring in all four entities (adjust this path to your project)
use entities::{author, books, loan, member};

// helper that turns a small number into a fixed, repeatable UUID
fn uid(n: u128) -> Uuid {
    // build the UUID directly from the number (no random generation needed)
    Uuid::from_u128(n)
} // end of helper

// seeds the database; returns a DbErr if anything fails
pub async fn seed(db: &DatabaseConnection) -> Result<(), DbErr> {
    // DEV ONLY: wipe the tables first so the seed can be re-run safely
    // delete in child -> parent order so foreign keys never block a delete
    // loan::Entity::delete_many().exec(db).await?; // loans reference members and books
    // member::Entity::delete_many().exec(db).await?; // members are referenced only by loans
    // books::Entity::delete_many().exec(db).await?; // books reference authors
    // author::Entity::delete_many().exec(db).await?; // authors go last

    // capture one timestamp to reuse as "now" for every row
    let now = Utc::now();

    // ---------- AUTHORS (20 rows: ids 1..=20) ----------
    // (id, username) pairs; authors 3, 19 and 20 get no books on purpose (tests empty lists)
    let authors = [
        (1u128, "chinua_achebe"),
        (2, "chimamanda_adichie"),
        (3, "wole_soyinka"),
        (4, "ngugi_wa_thiongo"),
        (5, "buchi_emecheta"),
        (6, "ben_okri"),
        (7, "tsitsi_dangarembga"),
        (8, "nadine_gordimer"),
        (9, "chinelo_okparanta"),
        (10, "helon_habila"),
        (11, "teju_cole"),
        (12, "noviolet_bulawayo"),
        (13, "yaa_gyasi"),
        (14, "sefi_atta"),
        (15, "flora_nwapa"),
        (16, "cyprian_ekwensi"),
        (17, "ayi_kwei_armah"),
        (18, "mariama_ba"),
        (19, "amos_tutuola"),
        (20, "nuruddin_farah"),
    ]
    // turn each pair into an insertable row
    .map(|(id, username)| author::ActiveModel {
        id: Set(uid(id)), // fixed UUID from the number
        username: Set(username.to_string()), // author's username
        created_at: Set(now), // creation time
    });
    // insert all authors first, because books reference them
    author::Entity::insert_many(authors).exec(db).await?;

    // ---------- BOOKS (25 rows: ids 101..=125) ----------
    // (book id, author id, bookname slug, title)
    let books_data = [
        (101u128, 1u128, "things-fall-apart", "Things Fall Apart"),
        (102, 1, "arrow-of-god", "Arrow of God"),
        (103, 1, "no-longer-at-ease", "No Longer at Ease"),
        (104, 2, "half-of-a-yellow-sun", "Half of a Yellow Sun"),
        (105, 2, "americanah", "Americanah"),
        (106, 2, "purple-hibiscus", "Purple Hibiscus"),
        (107, 4, "petals-of-blood", "Petals of Blood"),
        (108, 4, "a-grain-of-wheat", "A Grain of Wheat"),
        (109, 5, "the-joys-of-motherhood", "The Joys of Motherhood"),
        (110, 5, "second-class-citizen", "Second-Class Citizen"),
        (111, 6, "the-famished-road", "The Famished Road"),
        (112, 7, "nervous-conditions", "Nervous Conditions"),
        (113, 8, "burgers-daughter", "Burger's Daughter"),
        (114, 9, "under-the-udala-trees", "Under the Udala Trees"),
        (115, 10, "waiting-for-an-angel", "Waiting for an Angel"),
        (116, 11, "open-city", "Open City"),
        (117, 12, "we-need-new-names", "We Need New Names"),
        (118, 13, "homegoing", "Homegoing"),
        (119, 14, "everything-good-will-come", "Everything Good Will Come"),
        (120, 15, "efuru", "Efuru"),
        (121, 16, "jagua-nana", "Jagua Nana"),
        (122, 17, "the-beautyful-ones-are-not-yet-born", "The Beautyful Ones Are Not Yet Born"),
        (123, 18, "so-long-a-letter", "So Long a Letter"),
        (124, 11, "every-day-is-for-the-thief", "Every Day Is for the Thief"),
        (125, 13, "transcendent-kingdom", "Transcendent Kingdom"),
    ]
    // turn each tuple into an insertable row
    .map(|(id, author_id, bookname, title)| books::ActiveModel {
        id: Set(uid(id)), // book UUID
        author_id: Set(uid(author_id)), // FK -> author.id
        bookname: Set(bookname.to_string()), // short slug name
        title: Set(title.to_string()), // display title
        created_at: Set(now), // creation time
    });
    // insert all books (authors already exist, so the FK is satisfied)
    books::Entity::insert_many(books_data).exec(db).await?;

    // ---------- MEMBERS (20 rows: ids 201..=220) ----------
    // (member id, username); email is built from the username below so it stays unique
    let members = [
        (201u128, "ada_obi"),
        (202, "tunde_bakare"),
        (203, "chioma_eze"),
        (204, "emeka_nwosu"),
        (205, "fatima_bello"),
        (206, "kunle_adeyemi"),
        (207, "ngozi_okonkwo"),
        (208, "yusuf_ibrahim"),
        (209, "amara_okoye"),
        (210, "segun_ojo"),
        (211, "zainab_musa"),
        (212, "ifeanyi_okafor"),
        (213, "blessing_udo"),
        (214, "david_mensah"),
        (215, "aisha_diallo"),
        (216, "kwame_asante"),
        (217, "lerato_mokoena"),
        (218, "tendai_moyo"),
        (219, "halima_sani"),
        (220, "chidi_anozie"),
    ]
    // turn each pair into an insertable row
    .map(|(id, username)| member::ActiveModel {
        id: Set(uid(id)), // member UUID
        username: Set(username.to_string()), // member username
        email: Set(format!("{username}@library.test")), // unique email (column is unique)
        created_at: Set(now), // creation time
    });
    // insert all members
    member::Entity::insert_many(members).exec(db).await?;

    // ---------- LOANS (26 rows: ids 301..=326) ----------
    // (loan id, member id, book id, borrowed N days ago, returned_after)
    // returned_after = Some(d): returned d days after borrowing (d > 14 means it came back late)
    // returned_after = None: still out (overdue when borrowed more than 14 days ago)
    let loans = [
        (301u128, 201u128, 101u128, 60i64, Some(10i64)), // returned on time
        (302, 201, 105, 45, Some(20)), // returned late
        (303, 202, 104, 40, Some(12)), // returned on time
        (304, 202, 111, 30, None), // still out, overdue
        (305, 203, 112, 28, Some(14)), // returned exactly on the due date
        (306, 203, 116, 5, None), // still out, not due yet
        (307, 204, 118, 50, Some(9)), // returned on time
        (308, 205, 107, 35, Some(30)), // returned very late
        (309, 205, 108, 8, None), // still out, not due yet
        (310, 206, 109, 22, None), // still out, overdue
        (311, 206, 123, 70, Some(13)), // returned on time
        (312, 207, 102, 3, None), // still out, not due yet
        (313, 208, 119, 55, Some(15)), // returned one day late
        (314, 208, 121, 18, None), // still out, overdue
        (315, 209, 114, 12, None), // still out, not due yet
        (316, 210, 117, 42, Some(7)), // returned early
        (317, 211, 125, 2, None), // still out, not due yet
        (318, 212, 113, 33, Some(25)), // returned late
        (319, 213, 120, 26, None), // still out, overdue
        (320, 214, 124, 15, None), // still out, one day overdue
        (321, 215, 115, 9, None), // still out, not due yet
        (322, 216, 106, 48, Some(11)), // returned on time
        (323, 217, 110, 20, None), // still out, overdue
        (324, 218, 103, 6, None), // still out, not due yet
        (325, 219, 122, 38, Some(14)), // returned on the due date
        (326, 220, 101, 1, None), // still out, borrowed yesterday
    ]
    // turn each tuple into an insertable row (block body because we compute dates first)
    .map(|(id, member_id, book_id, days_ago, returned_after)| {
        let borrowed_at = now - Duration::days(days_ago); // when the loan started
        loan::ActiveModel {
            id: Set(uid(id)), // loan UUID
            member_id: Set(uid(member_id)), // FK -> member.id
            book_id: Set(uid(book_id)), // FK -> books.id
            borrowed_at: Set(borrowed_at), // loan start
            due_date: Set(borrowed_at + Duration::days(14)), // 14-day loan period
            returned: Set(returned_after.is_some()), // true only if a return offset exists
            returned_at: Set(returned_after.map(|d| borrowed_at + Duration::days(d))), // None while still out
        }
    });
    // insert all loans last, because they reference members and books
    loan::Entity::insert_many(loans).exec(db).await?;

    // report success
    Ok(())
} // end of seed