<?php
namespace Demo\Shop;

interface Priced
{
    public function total(): int;
}

trait Currency
{
    public function currency(): string
    {
        return 'USD';
    }
}

class Cart implements Priced
{
    use Currency;

    public function total(): int
    {
        return 42;
    }
}
