# Receipts

The client creates a receipt, reverses it, has szamlazz.hu email it, and asks for its data.

## Creating a receipt

szamlazz.hu needs at least the prefix of the receipt number, the payment method and the currency. As with an invoice, szamlazz.hu does not calculate: send every amount of every line.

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

### The fields of a receipt

| Setter | What it sets |
| --- | --- |
| `prefix` | The prefix of the receipt number. |
| `payment_method` | How the receipt is paid. |
| `currency` | The currency of the amounts. |
| `exchange_rate`, `exchange_bank` | The rate and the bank of a foreign currency. |
| `comment` | A comment printed on the receipt. |
| `pdf_template` | The name of the PDF template. |
| `buyer_ledger_id` | The buyer's identifier in the ledger. |
| `order_number` | The number of the order the receipt belongs to. You can look the receipt up by it later. |
| `call_id` | An identifier of the request, which makes szamlazz.hu refuse a repeated one. |
| `item`, `items` | The lines of the receipt. |
| `credit_note` | A payment of the receipt. |

### Payments

A `ReceiptCreditNote` tells how a part of the total was paid. It is paid in cash unless it says otherwise, and a receipt takes up to five of them:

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

A sixth credit note fails the request with `Error::TooManyCreditNotes` before anything is sent.

### Avoiding a duplicate

A request can time out after szamlazz.hu created the receipt. Give the request a `call_id` of your own, such as the identifier of the sale, and szamlazz.hu refuses a second request with the same identifier:

```rust
use netipar_szamlazzhu::Receipt;

let receipt = Receipt::new().prefix("NYGTA").call_id("sale-42");
# let _ = receipt;
```

## Reversing a receipt

A reverse (storno) receipt names the receipt it reverses:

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

## Emailing a receipt

`send_receipt` has szamlazz.hu email a receipt. With the receipt's number alone, szamlazz.hu sends the email as it sent it last; the other details set the address, the reply-to address, the subject and the text:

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

## Asking for a receipt

Look a receipt up by its number, or by the number of its order:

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

The answer holds the receipt's PDF when `SZAMLAZZHU_DOWNLOAD_PDF` is on.

## The answer

Every receipt request returns a `ReceiptResponse`:

| Method | What it gives |
| --- | --- |
| `receipt_number()` | The number of the receipt. |
| `id()` | The identifier of the receipt at szamlazz.hu. |
| `kind()` | The type code of the receipt, such as `NY` for a receipt and `SN` for a reverse receipt. |
| `is_reversed()` | Whether the receipt has been reversed. |
| `reversed_receipt_number()` | The receipt a reverse receipt reverses. |
| `created()` | The date of issue, as szamlazz.hu writes it. |
| `payment_method()`, `currency()` | The payment method and the currency, as szamlazz.hu writes them. |
| `is_test()` | Whether a test account created the receipt. |
| `pdf()` | The PDF as bytes, when `SZAMLAZZHU_DOWNLOAD_PDF` is on. |
| `stored_pdf()` | The path of the PDF on the storage disk, when the client [stored it](stored-files.md). |
| `xml()` | The whole answer, which also holds the items, the totals and the payments. |

A request szamlazz.hu refuses fails with `Error::Agent`. See [Answers and errors](answers-and-errors.md).
