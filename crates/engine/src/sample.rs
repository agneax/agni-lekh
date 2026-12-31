//! Built-in sample documents and daily-life templates for Agni Lekh (generated in code).

use std::sync::Arc;
use agnilekh_doc::para::InlineObject;
use agnilekh_doc::props::{Align, Border, BorderStyle, Borders, CharProps, NumRef, Rgb, TabAlign, TabLeader, TabStop, TextColor};
use agnilekh_doc::{Block, Document, ListKind, Paragraph, PartKind, Table, para_block};

fn para(text: &str) -> Paragraph {
    Paragraph::with_text(text, CharProps::default())
}

fn styled(text: &str, style: &str) -> Paragraph {
    para(text).styled(style)
}

fn centered(text: &str, style: &str) -> Paragraph {
    let mut p = styled(text, style);
    p.props.align = Some(Align::Center);
    p
}

/// Append text with formatting to a paragraph.
fn add(p: &mut Paragraph, text: &str, props: CharProps) {
    let at = p.len();
    let _ = p.insert_text(at, text, &props);
}

fn bold() -> CharProps {
    CharProps { bold: Some(true), ..Default::default() }
}

fn italic() -> CharProps {
    CharProps { italic: Some(true), ..Default::default() }
}

fn accent_bold() -> CharProps {
    CharProps { bold: Some(true), color: Some(TextColor::Rgb(Rgb(0xe8, 0x59, 0x0c))), ..Default::default() }
}

fn tab_row(left: &str, right: &str) -> Block {
    let mut p = para(left);
    p.props.tabs = Some(vec![TabStop { pos: 468.0, align: TabAlign::Right, leader: TabLeader::None }]);
    if !right.is_empty() {
        add(&mut p, &format!("\t{right}"), italic());
    }
    Block::Para(p)
}

fn make_table(rows: &[&[&str]], style: &str) -> Block {
    let cols = rows.first().map_or(1, |r| r.len());
    let mut t = Table::new(rows.len(), cols, 468.0);
    t.props.style = Some(style.into());
    for (r, row) in rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = t.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                cell.blocks = vec![para_block(para(txt))];
            }
        }
    }
    if let Some(r) = t.rows.first_mut() {
        r.props.header = true;
    }
    Block::Table(t)
}

fn add_bullets(d: &mut Document, b: &mut Vec<Block>, items: &[(&str, &str)]) {
    let mut num = (*d.numbering).clone();
    let list = num.add_list(ListKind::Bullet);
    d.numbering = Arc::new(num);
    for (lead, rest) in items {
        let mut p = Paragraph::new().styled("ListParagraph");
        if !lead.is_empty() {
            add(&mut p, lead, bold());
        }
        add(&mut p, rest, CharProps::default());
        p.props.numbering = Some(NumRef { num: list, level: 0 });
        b.push(Block::Para(p));
    }
}

fn add_numbered(d: &mut Document, b: &mut Vec<Block>, items: &[&str]) {
    let mut num = (*d.numbering).clone();
    let list = num.add_list(ListKind::Numbered);
    d.numbering = Arc::new(num);
    for s in items {
        let mut p = para(s).styled("ListParagraph");
        p.props.numbering = Some(NumRef { num: list, level: 0 });
        b.push(Block::Para(p));
    }
}

fn add_page_footer_and_header(d: &mut Document, header_text: &str) {
    let mut f = Paragraph::new().styled("Footer");
    f.props.align = Some(Align::Center);
    let _ = f.insert_object(
        0,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let fid = d.add_part(PartKind::Footer, vec![para_block(f)]);
    d.last_section.footers.default = Some(fid);
    let mut hd = styled(header_text, "Header");
    hd.props.borders = Some(Borders {
        bottom: Some(Border { style: BorderStyle::Single, width: 0.5, color: Some(Rgb(0xBF, 0xBF, 0xBF)), space: 4.0 }),
        ..Default::default()
    });
    let hid = d.add_part(PartKind::Header, vec![para_block(hd)]);
    d.last_section.headers.default = Some(hid);
}

/// 1. Showcase sample document: Agni Lekh Quick Guide.
pub fn sample_document() -> Document {
    let mut d = Document::new();
    d.core.title = "Agni Lekh Quick Guide".into();
    d.core.creator = "Agni Lekh by AgneaxOS".into();
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Agni Lekh Quick Guide", "Title")),
        Block::Para(styled("Fast, native word processing for AgneaxOS — write, format, and export offline", "Subtitle")),
    ];
    let mut intro = para("Welcome to ");
    add(&mut intro, "Agni Lekh", accent_bold());
    add(
        &mut intro,
        ". Built in safe Rust for speed and privacy, it supports rich formatting, tables, styles, comments, track changes, and seamless PDF export.",
        CharProps::default(),
    );
    b.push(Block::Para(intro));
    b.push(Block::Para(styled("Everyday Tools", "Heading1")));
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("Styles & Headings: ", "Structure long documents and jump between sections in the Navigation Pane."),
            ("Tables & Lists: ", "Organize budgets, schedules, and reports cleanly."),
            ("Focus Mode: ", "Hide menus and toolbars for distraction-free writing."),
            ("System Theme & Accents: ", "Follows your OS theme by default or lets you pick Saffron, Ocean, Emerald, and more in Options."),
        ],
    );
    let mut quote = styled("Good writing begins with a calm page and zero distractions.", "Quote");
    quote.props.space_before = Some(10.0);
    b.push(Block::Para(quote));
    b.push(Block::Para(styled("Essential Shortcuts", "Heading2")));
    b.push(make_table(
        &[
            &["Shortcut", "Action", "Tab"],
            &["Ctrl + B / I / U", "Bold, Italic, Underline", "Home"],
            &["Ctrl + H", "Find and Replace", "Home"],
            &["Ctrl + S", "Save Document (.docx)", "File"],
            &["Alt + Q", "Search Any Command", "Title Bar"],
        ],
        "GridTable4AccentBlue",
    ));
    b.push(Block::Para(styled("Getting Started", "Heading2")));
    add_numbered(
        &mut d,
        &mut b,
        &[
            "Open File -> New to browse 14 ready-to-use daily-life templates.",
            "Customize your Interface Theme and Accent Colour in File -> Options -> General.",
            "Export your finished work to PDF or DOCX in one click.",
        ],
    );
    d.body = b.into_iter().map(Arc::new).collect();
    add_page_footer_and_header(&mut d, "Agni Lekh by AgneaxOS\t\tQuick Guide");
    d
}

/// 2. Formal Block Letter.
pub fn letter() -> Document {
    let mut d = Document::new();
    d.core.title = "Formal Letter".into();
    let date = crate::cmd::insert::format_date("MMMM d, yyyy");
    let lines: Vec<Paragraph> = vec![
        styled("Aarav Sharma", "Title"),
        para("42 MG Road, Indiranagar · Bengaluru 560038 · aarav.sharma@example.com · +91 98765 43210"),
        para(""),
        para(&date),
        para(""),
        para("Priya Nair"),
        para("Operations Manager, Horizon Tech Solutions"),
        para("18 Cyber Park, Sector 44, Gurugram 122003"),
        para(""),
        para("Subject: Request for Partnership Meeting Next Week"),
        para(""),
        para("Dear Priya,"),
        para(
            "I hope you are having a productive week. Following our brief conversation at the summit, I would love to schedule a 30-minute call to discuss how our teams can collaborate on the upcoming Q2 rollout.",
        ),
        para(
            "I have prepared a short overview of timelines and resource requirements. Please let me know what time works best for you on Tuesday or Wednesday afternoon.",
        ),
        para("Warm regards,"),
        para(""),
        para("Aarav Sharma"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// 3. Modern Résumé / CV.
pub fn resume() -> Document {
    let mut d = Document::new();
    d.core.title = "Modern Résumé".into();
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Ananya Verma", "Title")),
        Block::Para(para("Product Designer · Pune, India · ananya.verma@example.com · +91 98200 11223")),
        Block::Para(styled("Summary", "Heading1")),
        Block::Para(para("User-focused product designer with 5+ years of experience crafting desktop and mobile productivity tools, design systems, and accessible interfaces.")),
        Block::Para(styled("Experience", "Heading1")),
        tab_row("Senior Product Designer — PixelCraft Studio", "2023 – Present"),
    ];
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("", "Led end-to-end redesign of the core document editor, improving task completion speed by 28%."),
            ("", "Built a unified light/dark token system across desktop and tablet screens."),
        ],
    );
    b.push(tab_row("UI/UX Designer — BrightWave Apps", "2020 – 2023"));
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("", "Designed responsive workflows and conducted 40+ usability interviews."),
            ("", "Partnered with engineering to ship accessible keyboard-first navigation."),
        ],
    );
    b.push(Block::Para(styled("Education", "Heading1")));
    b.push(tab_row("B.Des in Interaction Design — National Institute of Design", "2016 – 2020"));
    b.push(Block::Para(styled("Skills", "Heading1")));
    b.push(Block::Para(para("UI/UX Design · Design Systems · Prototyping · Accessibility (WCAG) · Typography · User Research")));
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 4. Project Report.
pub fn report() -> Document {
    let mut d = Document::new();
    d.core.title = "Project Report".into();
    let date = crate::cmd::insert::format_date("MMMM d, yyyy");
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Quarterly Project Report", "Title")),
        Block::Para(styled(&format!("Q4 Performance & Delivery Review · {date}"), "Subtitle")),
        Block::Para(styled("Executive Summary", "Heading1")),
        Block::Para(para("The Q4 release cycle met all primary reliability and speed milestones ahead of schedule. System resource usage dropped by 18% while user satisfaction rose across all core workflows.")),
        Block::Para(styled("Key Metrics", "Heading1")),
        make_table(
            &[
                &["Metric", "Target", "Actual", "Status"],
                &["Build Success Rate", "98%", "99.4%", "On Track"],
                &["Cold Startup Time", "< 1.5s", "0.9s", "Exceeded"],
                &["Critical Bugs", "0", "0", "On Track"],
                &["Documentation Coverage", "90%", "95%", "Exceeded"],
            ],
            "GridTable4AccentBlue",
        ),
        Block::Para(styled("Next Quarter Priorities", "Heading1")),
    ];
    add_numbered(
        &mut d,
        &mut b,
        &[
            "Expand automated regression coverage for document export.",
            "Finalize localization review for regional languages.",
            "Publish v1.1 performance benchmarks.",
        ],
    );
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 5. Invoice.
pub fn invoice() -> Document {
    let mut d = Document::new();
    d.core.title = "Invoice".into();
    let date = crate::cmd::insert::format_date("dd MMM yyyy");
    let b: Vec<Block> = vec![
        Block::Para(styled("INVOICE", "Title")),
        Block::Para(styled("Invoice #INV-2026-042", "Subtitle")),
        tab_row("From: Rohan Mehta Consulting", &format!("Date: {date}")),
        tab_row("Bill To: GreenLeaf Retail Pvt. Ltd.", "Due: Net 15 Days"),
        Block::Para(para("")),
        Block::Para(styled("Services & Items", "Heading1")),
        make_table(
            &[
                &["Description", "Qty", "Rate", "Amount"],
                &["Website UI Redesign", "1", "₹25,000", "₹25,000"],
                &["Performance Optimization", "10 hrs", "₹1,500/hr", "₹15,000"],
                &["Monthly Maintenance & Support", "1", "₹5,000", "₹5,000"],
                &["Subtotal", "", "", "₹45,000"],
                &["GST (18%)", "", "", "₹8,100"],
                &["Total Due", "", "", "₹53,100"],
            ],
            "GridTable4AccentBlue",
        ),
        Block::Para(styled("Payment Instructions", "Heading2")),
        Block::Para(para("Please transfer via UPI / NEFT within 15 days. Include Invoice #INV-2026-042 in the payment reference. Thank you for your business!")),
    ];
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 6. Meeting Notes.
pub fn meeting() -> Document {
    let mut d = Document::new();
    d.core.title = "Meeting Notes".into();
    let date = crate::cmd::insert::format_date("MMMM d, yyyy");
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Weekly Team Sync — Meeting Notes", "Title")),
        Block::Para(styled(&format!("Date: {date} · Location: Conference Room B / Online"), "Subtitle")),
        Block::Para(styled("Attendees", "Heading2")),
        Block::Para(para("Shivam (Lead), Neha (Design), Vikram (Backend), Sara (QA)")),
        Block::Para(styled("Agenda & Key Decisions", "Heading1")),
    ];
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("Release 1.0 Checklist: ", "All core features verified; packaging pipeline finalized."),
            ("UI Polish: ", "Simplified title bar and synced defaults with OS theme and accent."),
            ("Customer Feedback: ", "Added 14 everyday document templates for quick start."),
        ],
    );
    b.push(Block::Para(styled("Action Items", "Heading1")));
    b.push(make_table(
        &[
            &["Task", "Owner", "Due Date", "Status"],
            &["Verify .deb install on clean VM", "Vikram", "Friday", "In Progress"],
            &["Update user guide screenshots", "Neha", "Thursday", "Done"],
            &["Run final regression suite", "Sara", "Friday", "Pending"],
        ],
        "GridTable4AccentBlue",
    ));
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 7. Leave Application.
pub fn leave() -> Document {
    let mut d = Document::new();
    d.core.title = "Leave Application".into();
    let date = crate::cmd::insert::format_date("MMMM d, yyyy");
    let lines: Vec<Paragraph> = vec![
        styled("Leave Application", "Title"),
        para(&format!("Date: {date}")),
        para(""),
        para("To,"),
        para("The HR Manager / Reporting Lead"),
        para("Department of Engineering"),
        para(""),
        para("Subject: Application for 3 Days Casual Leave"),
        para(""),
        para("Respected Sir/Madam,"),
        para(
            "I am writing to request casual leave for 3 days from [Start Date] to [End Date] due to an urgent family commitment. I will resume my regular duties on [Return Date].",
        ),
        para(
            "I have completed all priority tasks for the current sprint and handed over urgent items to [Colleague Name]. I will remain reachable by phone in case of any emergency.",
        ),
        para("Thank you for considering my request."),
        para(""),
        para("Yours sincerely,"),
        para("Your Name · Employee ID: #1042"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// 8. Project Proposal.
pub fn proposal() -> Document {
    let mut d = Document::new();
    d.core.title = "Project Proposal".into();
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Project Proposal", "Title")),
        Block::Para(styled("Smart Inventory & Billing Portal for Local Retailers", "Subtitle")),
        Block::Para(styled("1. Problem Statement", "Heading1")),
        Block::Para(para("Small retail stores spend hours reconciling paper invoices and tracking low-stock items manually. A lightweight desktop-first tool removes errors and saves 6+ hours weekly.")),
        Block::Para(styled("2. Proposed Solution & Deliverables", "Heading1")),
    ];
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("Fast Billing: ", "Barcode-ready invoice generation with instant PDF receipt export."),
            ("Stock Alerts: ", "Automated low-inventory notifications and supplier reorder lists."),
            ("Offline-First: ", "Works reliably without internet and backs up locally."),
        ],
    );
    b.push(Block::Para(styled("3. Timeline & Milestones", "Heading1")));
    b.push(make_table(
        &[
            &["Phase", "Deliverable", "Duration"],
            &["Phase 1", "UI Prototype & Database Schema", "2 Weeks"],
            &["Phase 2", "Core Billing & Stock Engine", "4 Weeks"],
            &["Phase 3", "Testing, Training & Rollout", "2 Weeks"],
        ],
        "GridTable4AccentBlue",
    ));
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 9. Study Notes.
pub fn study() -> Document {
    let mut d = Document::new();
    d.core.title = "Study Notes".into();
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Study Notes: Operating Systems — Memory Management", "Title")),
        Block::Para(styled("Course: CS-301 · Chapter 4 Summary", "Subtitle")),
        Block::Para(styled("Core Concepts", "Heading1")),
    ];
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("Paging: ", "Divides physical memory into fixed-size frames and logical memory into equal-size pages to avoid external fragmentation."),
            ("Virtual Memory: ", "Allows processes to execute even when not entirely loaded in RAM using demand paging."),
            ("TLB (Translation Lookaside Buffer): ", "High-speed hardware cache that speeds up virtual-to-physical address translation."),
        ],
    );
    b.push(Block::Para(styled("Key Comparison", "Heading2")));
    b.push(make_table(
        &[
            &["Technique", "Fragmentation", "Overhead"],
            &["Paging", "Internal (small)", "Page table memory"],
            &["Segmentation", "External", "Segment registers & bounds"],
        ],
        "GridTable4AccentBlue",
    ));
    b.push(Block::Para(styled("Quick Revision Questions", "Heading1")));
    add_numbered(
        &mut d,
        &mut b,
        &[
            "Explain the difference between internal and external fragmentation.",
            "How does a page fault get handled by the OS kernel?",
            "Why is LRU page replacement preferred over FIFO?",
        ],
    );
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 10. Daily Planner.
pub fn todo() -> Document {
    let mut d = Document::new();
    d.core.title = "Daily Planner".into();
    let date = crate::cmd::insert::format_date("EEEE, MMMM d, yyyy");
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Daily Planner & Focus Sheet", "Title")),
        Block::Para(styled(&date, "Subtitle")),
        Block::Para(styled("Top 3 Priorities Today", "Heading1")),
    ];
    add_numbered(
        &mut d,
        &mut b,
        &[
            "Finish quarterly budget review before noon.",
            "Send follow-up email to design team.",
            "30-minute evening walk and reading.",
        ],
    );
    b.push(Block::Para(styled("Time-Blocked Schedule", "Heading1")));
    b.push(make_table(
        &[
            &["Time", "Focus Block", "Done"],
            &["09:00 – 11:00", "Deep Work: Project Drafting", "[ ]"],
            &["11:30 – 12:30", "Team Sync & Emails", "[ ]"],
            &["14:00 – 16:30", "Client Deliverables & Review", "[ ]"],
            &["17:00 – 17:30", "Wrap-up & Tomorrow's Plan", "[ ]"],
        ],
        "GridTable4AccentBlue",
    ));
    b.push(Block::Para(styled("Evening Reflection", "Heading2")));
    b.push(Block::Para(para("What went well today? What is one thing to improve tomorrow?")));
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 11. Monthly Budget.
pub fn expense() -> Document {
    let mut d = Document::new();
    d.core.title = "Monthly Budget".into();
    let month = crate::cmd::insert::format_date("MMMM yyyy");
    let b: Vec<Block> = vec![
        Block::Para(styled("Personal Monthly Budget", "Title")),
        Block::Para(styled(&format!("Budget Sheet for {month}"), "Subtitle")),
        Block::Para(styled("Income & Savings Summary", "Heading1")),
        make_table(
            &[
                &["Category", "Planned", "Actual", "Difference"],
                &["Monthly Income", "₹75,000", "₹75,000", "₹0"],
                &["Savings & SIP Goal", "₹20,000", "₹20,000", "₹0"],
            ],
            "GridTable4AccentBlue",
        ),
        Block::Para(styled("Monthly Expenses", "Heading1")),
        make_table(
            &[
                &["Expense Item", "Budgeted", "Spent", "Notes"],
                &["Rent & Maintenance", "₹18,000", "₹18,000", "Paid on 1st"],
                &["Groceries & Essentials", "₹10,000", "₹9,200", "Under budget"],
                &["Utilities & Internet", "₹3,500", "₹3,400", "Electricity + Fiber"],
                &["Transport & Fuel", "₹4,500", "₹4,100", "Metro + Fuel"],
                &["Dining & Leisure", "₹6,000", "₹5,500", "Weekend outings"],
                &["Total Expenses", "₹42,000", "₹40,200", "₹1,800 saved"],
            ],
            "GridTable4AccentBlue",
        ),
    ];
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 12. Recipe Card.
pub fn recipe() -> Document {
    let mut d = Document::new();
    d.core.title = "Recipe Card".into();
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Homemade Masala Chai & Ginger Biscuits", "Title")),
        Block::Para(styled("Prep: 5 mins · Cook: 10 mins · Servings: 2 Cups", "Subtitle")),
        Block::Para(styled("Ingredients", "Heading1")),
    ];
    add_bullets(
        &mut d,
        &mut b,
        &[
            ("Water & Milk: ", "1 cup water, 1 cup whole milk"),
            ("Tea Leaves: ", "2 tsp Assam CTC black tea leaves"),
            ("Spices: ", "1 inch crushed fresh ginger, 2 green cardamom pods, 1 small cinnamon stick"),
            ("Sweetener: ", "2 tsp sugar or jaggery (to taste)"),
        ],
    );
    b.push(Block::Para(styled("Instructions", "Heading1")));
    add_numbered(
        &mut d,
        &mut b,
        &[
            "Bring water, crushed ginger, cardamom, and cinnamon to a gentle boil for 2 minutes.",
            "Add tea leaves and simmer for 2 minutes until rich amber color develops.",
            "Pour in milk and sugar; bring to a rolling boil twice, lowering heat in between.",
            "Strain into warm cups and serve immediately.",
        ],
    );
    b.push(Block::Para(styled("Chef's Tip", "Heading2")));
    b.push(Block::Para(para("Crush the cardamom pods lightly just before boiling so the essential oils infuse cleanly.")));
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 13. Certificate of Achievement.
pub fn certificate() -> Document {
    let mut d = Document::new();
    d.core.title = "Certificate of Achievement".into();
    let date = crate::cmd::insert::format_date("MMMM d, yyyy");
    let b: Vec<Block> = vec![
        Block::Para(centered("", "Normal")),
        Block::Para(centered("CERTIFICATE OF ACHIEVEMENT", "Title")),
        Block::Para(centered("PROUDLY PRESENTED TO", "Subtitle")),
        Block::Para(centered("", "Normal")),
        Block::Para(centered("[Recipient Full Name]", "Heading1")),
        Block::Para(centered("", "Normal")),
        Block::Para(centered(
            "In recognition of outstanding dedication, creativity, and successful completion of the AgneaxOS Open Source Workshop.",
            "Normal",
        )),
        Block::Para(centered("", "Normal")),
        Block::Para(centered(&format!("Awarded on {date}"), "Normal")),
        Block::Para(centered("", "Normal")),
        tab_row("_________________________", "_________________________"),
        tab_row("Program Director", "Lead Instructor"),
    ];
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

/// 14. Event / Workshop Agenda.
pub fn agenda() -> Document {
    let mut d = Document::new();
    d.core.title = "Workshop Agenda".into();
    let date = crate::cmd::insert::format_date("MMMM d, yyyy");
    let b: Vec<Block> = vec![
        Block::Para(styled("Community Tech Workshop — Event Agenda", "Title")),
        Block::Para(styled(&format!("Date: {date} · Venue: Main Auditorium"), "Subtitle")),
        Block::Para(styled("Welcome", "Heading1")),
        Block::Para(para("Thank you for joining us! Below is the full schedule for today's sessions, hands-on labs, and networking break.")),
        Block::Para(styled("Schedule", "Heading1")),
        make_table(
            &[
                &["Time", "Session", "Speaker"],
                &["09:30 – 10:00", "Registration & Morning Tea", "Host Team"],
                &["10:00 – 10:45", "Keynote: Fast Native Apps on Linux", "Shivam K."],
                &["11:00 – 12:30", "Hands-on Lab: Rust & Desktop UI", "Aarav S."],
                &["12:30 – 13:30", "Lunch & Open Networking", "All"],
                &["13:30 – 15:00", "Lightning Talks & Q&A", "Community"],
            ],
            "GridTable4AccentBlue",
        ),
    ];
    d.body = b.into_iter().map(Arc::new).collect();
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_valid() {
        let all = [
            sample_document(),
            letter(),
            resume(),
            report(),
            invoice(),
            meeting(),
            leave(),
            proposal(),
            study(),
            todo(),
            expense(),
            recipe(),
            certificate(),
            agenda(),
        ];
        for d in all {
            assert!(d.word_count() > 10, "template {:?} too short", d.core.title);
            let l = agnilekh_layout::layout(&d, &mut agnilekh_layout::LayoutCache::new(), &Default::default());
            assert!(!l.pages.is_empty(), "template {:?} produced no pages", d.core.title);
        }
    }
}
