<?php
namespace Demo\Support;

function format_money(int $amount): string
{
    return '$' . $amount;
}
