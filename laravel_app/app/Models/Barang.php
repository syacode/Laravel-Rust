<?php

namespace App\Models;

// app/Models/Barang.php
class Barang extends Model
{
    protected $table = 'barang';
    protected $keyType = 'string';
    public $incrementing = false;
    protected $fillable = ['id','nama','harga','stok','kategori'];
}