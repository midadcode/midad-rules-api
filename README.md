# midad-rules-api

A small JSON API that serves the [midad-doctor](https://github.com/midadcode/midad-doctor) rules (MD-001 to MD-010) from [laravel-handbook](https://github.com/midadcode/laravel-handbook). It is built with the official [Laravel Rust framework](https://laravel.com/rust).

[العربية أدناه](#بالعربية)

## Endpoints

| Method | Path | Returns |
| --- | --- | --- |
| GET | `/health` | `{"status":"ok","rules":10}` |
| GET | `/rules` | `{"count":10,"data":[...]}` |
| GET | `/rules/{id}` | One rule. The ID is not case sensitive. Unknown IDs return `404`. |

A rule looks like this:

```json
{
  "id": "MD-001",
  "severity": "High",
  "title": "APP_DEBUG is enabled in a production configuration",
  "title_ar": "تفعيل APP_DEBUG في إعدادات الإنتاج",
  "summary": "...",
  "summary_ar": "...",
  "links": {
    "en": "https://github.com/midadcode/laravel-handbook/blob/main/rules/en/MD-001.md",
    "ar": "https://github.com/midadcode/laravel-handbook/blob/main/rules/ar/MD-001.md"
  }
}
```

## Run it

You need Rust 1.99 or newer (the Laravel Rust skeleton's minimum).

```shell
cargo run -- serve --port 8000
curl localhost:8000/rules/MD-001
cargo test
```

## Data

The rules live in [`data/rules.json`](data/rules.json) and are compiled into the binary. They are copied from the handbook. The handbook is the source of truth, and IDs never change.

## License

MIT.

## بالعربية

واجهة JSON صغيرة تقدّم قواعد [midad-doctor](https://github.com/midadcode/midad-doctor) (من MD-001 إلى MD-010) المأخوذة من [laravel-handbook](https://github.com/midadcode/laravel-handbook). مبنية على [إطار Laravel الرسمي للغة Rust](https://laravel.com/rust).

### المسارات

- `GET /health`: حالة الخدمة وعدد القواعد.
- `GET /rules`: كل القواعد.
- `GET /rules/{id}`: قاعدة واحدة. لا يهم حجم الحروف في المعرّف، والمعرّف غير الموجود يعيد `404`.

كل قاعدة فيها العنوان والملخص بالإنجليزية والعربية، ودرجة الخطورة، وروابط صفحتيها في الدليل.

### التشغيل

يلزم Rust بإصدار 1.99 أو أحدث:

```shell
cargo run -- serve --port 8000
cargo test
```

### الترخيص

MIT.
