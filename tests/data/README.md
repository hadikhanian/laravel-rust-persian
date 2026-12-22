# Reference corpus

`reference-dates.csv` maps Gregorian dates to Jalali dates:

```
gy,gm,gd,jy,jm,jd
1950,1,1,1328,10,11
```

- Every tenth Gregorian day from 1950-01-01 to 2050-01-01.
- Both ends of every Jalali month from 1402 to 1405, which is where leap-year
  and end-of-month errors surface.

3,749 rows. The values come from an independent implementation of the
calendar, not from this crate, so a mismatch means a real disagreement.

The file is a committed fixture: the test suite reads it directly and nothing
regenerates it during a build. To refresh it, produce the same columns from
another independent implementation and replace the file; keep the sampling
rule so the coverage stays comparable.
