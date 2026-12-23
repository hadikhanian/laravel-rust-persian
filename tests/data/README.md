# Reference fixtures

Every file here is output captured from an independent implementation of the
Jalali calendar and of the operations above, so a mismatch is a real
disagreement, not a re-run of the same code.

## `reference-dates.csv`

```
gy,gm,gd,jy,jm,jd
1950,1,1,1328,10,11
```

- Every tenth Gregorian day from 1950-01-01 to 2050-01-01.
- Both ends of every Jalali month from 1402 to 1405, where leap-year and
  end-of-month errors surface.

3,749 rows.

## `jalali-parse.csv`

```
input,gregorian
1403/01/01,2024-03-20
```

Every day of the ten Jalali years 1399–1408 written `Y/m/d`, with the Gregorian
day it names, plus inputs that must be rejected (`ERR`). 3,670 rows.

## `jalali-arithmetic.csv`

```
base,op,amount,result
1403/06/31,months,1,1403-07-30
```

Every day of 1403 and 1404 with month offsets `-13 -2 -1 1 2 7 12 13` and year
offsets `-1 1 4`, results in Jalali. 8,041 rows.

One deliberate difference is encoded in the test, not the data: where the
target year has no Esfand 30, the other implementation lets the day overflow
into Farvardin of the next year, and this crate keeps the last day of Esfand
instead. 30 Esfand 1403 plus a year is 29 Esfand 1404, not 1 Farvardin 1405.

## `jalali-boundaries.csv`

```
base,start_month,end_month,start_week,end_week,start_year,end_year
```

Every day of 1403. 366 rows.

## `jalali-names.csv`

```
base,weekday,month,written
1403/01/01,چهارشنبه,فروردین,01 فروردین 1403
```

Every day of 1403 with its weekday name, month name, and a written date. 366
rows. Compound weekday names are joined differently in the two outputs — one writes
`پنج شنبه` and `یکشنبه`, this crate writes `پنج‌شنبه` and `یک‌شنبه` with a
half-space — so the test compares the words without their joining.

The files are committed fixtures: the suite reads them directly and nothing
regenerates them during a build. To refresh one, produce the same columns from
an independent implementation and replace the file; keep the sampling rule so
the coverage stays comparable.
