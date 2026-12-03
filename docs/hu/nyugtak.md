# Nyugták

A kliens nyugtát készít, sztornózza, e-mailben elküldeti a szamlazz.hu-val, és lekérdezi az adatait.

## Nyugta készítése

A szamlazz.hu-nak legalább a nyugtaszám előtagja, a fizetési mód és a pénznem kell. Ahogy a számlánál, a szamlazz.hu itt sem számol: minden sor minden összegét küldd el.

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{
    Currency, PaymentMethod, Receipt, ReceiptCreditNote, ReceiptItem, Szamlazzhu, VatRate,
};

pub async fn sell(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let receipt = Receipt::new()
        .prefix("NYGTA")
        .payment_method(PaymentMethod::Cash)
        .currency(Currency::Huf)
        .comment("Thank you!")
        .item(
            ReceiptItem::new()
                .name("Product name")
                .quantity(1)
                .quantity_unit("db")
                .net_unit_price(10000)
                .vat(VatRate::percent(27))
                .net_price(10000)
                .vat_amount(2700)
                .gross_amount(12700),
        )
        .credit_note(ReceiptCreditNote::new(12700));

    let created = szamlazzhu.generate_receipt(&receipt).await?;

    Ok(created.receipt_number().unwrap_or_default().to_owned())
}
```

### A nyugta mezői

| Setter | Mit állít be |
| --- | --- |
| `prefix` | A nyugtaszám előtagja. |
| `payment_method` | A fizetés módja. |
| `currency` | Az összegek pénzneme. |
| `exchange_rate`, `exchange_bank` | A deviza árfolyama és az azt adó bank. |
| `comment` | A nyugtára nyomtatott megjegyzés. |
| `pdf_template` | A PDF-sablon neve. |
| `buyer_ledger_id` | A vevő főkönyvi azonosítója. |
| `order_number` | A rendelés száma, amelyhez a nyugta tartozik. Később ez alapján is lekérdezheted a nyugtát. |
| `call_id` | A kérés azonosítója, amelynek hatására a szamlazz.hu elutasítja a megismételt kérést. |
| `item`, `items` | A nyugta sorai. |
| `credit_note` | A nyugta egy kifizetése. |

### Kifizetések

A `ReceiptCreditNote` azt mondja meg, hogyan fizették ki a végösszeg egy részét. A fizetési módja készpénz, hacsak mást nem adsz meg, és egy nyugtára legfeljebb öt kerülhet belőle:

```rust
use netipar_szamlazzhu::{PaymentMethod, Receipt, ReceiptCreditNote};

let receipt = Receipt::new()
    .credit_note(ReceiptCreditNote::new(10000))
    .credit_note(
        ReceiptCreditNote::new(2700)
            .payment_method(PaymentMethod::CreditCard)
            .description("Card"),
    );
# let _ = receipt;
```

A hatodik jóváírás `Error::TooManyCreditNotes` hibával buktatja el a kérést, mielőtt bármi elmenne.

### Duplikáció elkerülése

Egy kérés azután is időtúllépésre futhat, hogy a szamlazz.hu elkészítette a nyugtát. Adj a kérésnek saját `call_id` azonosítót, például az eladás azonosítóját, és a szamlazz.hu elutasítja a második kérést, amely ugyanazzal az azonosítóval érkezik:

```rust
use netipar_szamlazzhu::Receipt;

let receipt = Receipt::new().prefix("NYGTA").call_id("sale-42");
# let _ = receipt;
```

## Nyugta sztornózása

A sztornó nyugta megnevezi a nyugtát, amelyet érvénytelenít:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{ReverseReceipt, Szamlazzhu};

pub async fn reverse(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<String> {
    let reversed = szamlazzhu
        .generate_reverse_receipt(&ReverseReceipt::new("NYGTA-2026-001").call_id("refund-42"))
        .await?;

    Ok(reversed.receipt_number().unwrap_or_default().to_owned())
}
```

## Nyugta küldése e-mailben

A `send_receipt` hatására a szamlazz.hu e-mailben elküldi a nyugtát. Ha csak a nyugta számát adod meg, a szamlazz.hu úgy küldi el, ahogy legutóbb; a többi adat a címzettet, a válaszcímet, a tárgyat és a szöveget állítja be:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{ReceiptEmail, Szamlazzhu};

pub async fn email(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<()> {
    let email = ReceiptEmail::new("NYGTA-2026-001")
        .to("customer@example.com")
        .reply_to("billing@example.com")
        .subject("Your receipt")
        .content("Thank you for your purchase.");

    szamlazzhu.send_receipt(&email).await?;

    Ok(())
}
```

## Nyugta lekérdezése

A nyugtát a számával vagy a rendelésének számával keresheted meg:

```rust
use laravel::container::Inject;
use netipar_szamlazzhu::{ReceiptLookup, Szamlazzhu};

pub async fn show(szamlazzhu: Inject<Szamlazzhu>) -> laravel::Result<bool> {
    let receipt = szamlazzhu
        .receipt_data(&ReceiptLookup::number("NYGTA-2026-001"))
        .await?;

    Ok(receipt.is_reversed())
}
```

A válasz a nyugta PDF-jét is tartalmazza, ha a `SZAMLAZZHU_DOWNLOAD_PDF` be van kapcsolva.

## A válasz

Minden nyugtakérés `ReceiptResponse`-t ad vissza:

| Metódus | Mit ad |
| --- | --- |
| `receipt_number()` | A nyugta száma. |
| `id()` | A nyugta azonosítója a szamlazz.hu-n. |
| `kind()` | A nyugta típuskódja, például `NY` a nyugta és `SN` a sztornó nyugta. |
| `is_reversed()` | Sztornózták-e a nyugtát. |
| `reversed_receipt_number()` | A nyugta, amelyet a sztornó nyugta érvénytelenít. |
| `created()` | A kiállítás dátuma, ahogy a szamlazz.hu írja. |
| `payment_method()`, `currency()` | A fizetési mód és a pénznem, ahogy a szamlazz.hu írja. |
| `is_test()` | Tesztfiók készítette-e a nyugtát. |
| `pdf()` | A PDF bájtokként, ha a `SZAMLAZZHU_DOWNLOAD_PDF` be van kapcsolva. |
| `stored_pdf()` | A PDF útvonala a tárolólemezen, ha a kliens [eltárolta](mentett-fajlok.md). |
| `xml()` | A teljes válasz, amely a tételeket, az összegeket és a kifizetéseket is tartalmazza. |

A szamlazz.hu által elutasított kérés `Error::Agent` hibával áll meg. Lásd: [Válaszok és hibák](valaszok-es-hibak.md).
