/* What the query of a language must find; csharp.txt is the result. */
using System;
using System.Collections.Generic;
using static System.Math;
using Item = Acme.Goods.Item;
global using Acme.Core;

[assembly: InternalsVisibleTo("Tests")]

namespace Acme.Shop;

public delegate void Opened<T>(object sender, T args) where T : EventArgs;

[Service("a { b"), Obsolete]
public sealed partial class Shop<T> : Base<T>, IStore, Acme.Core.IComparable<Shop<T>> where T : Item, new()
{
    private const int Limit = 10, Rest = Limits.Rest;
    [Inject] protected readonly List<Item> items = new();
    public event EventHandler<Item>? Sold;
    public event Opened<Item> Open { add { items.Add(value); } remove { } }

    public int Size { get; private set; } = Limit;
    public Item First => items[0];
    public Item this[int index] { get => items[index]; set { items[index] = value; } }

    public Shop(List<Item> items, int size) : base(size)
    {
        this.items = items;
        Size = size;
    }

    ~Shop() { Close(); }

    [Obsolete("x", error: true)]
    public async Task<R> VisitAsync<R>(Func<Item, R> f, params int[] more)
    {
        var first = items[0];
        foreach (var item in items)
        {
            if (item is Sale sale && sale.Open()) break;
            Check(item, limit: Limit);
        }
        if (first is not Sale { Price: > 0, Owner.Name: "x" } kept) return default;
        kept.Touch();
        items.ForEach(i => i.Touch(Limit));
        items.ForEach(Touch);
        using (var gate = first.Lock()) { gate.Hold(); }
        try { await first.LoadAsync().ConfigureAwait(false); }
        catch (ShopException e) when (e.Code == 1) { Report(e); }
        if (int.TryParse("1", out var number)) Report(number);
        var (left, right) = Split(first);
        var next = new Item(left) { Name = nameof(Shop), Size = right };
        var copy = next with { Size = number };
        var pair = new { Size = 1, next.Name, copy };
        var names = from x in items where x.Size > 1 let n = x.Name orderby n select n;
        string text = $"{first.Name} and {Size:x}";
        int Twice(int value) => value * 2;
        var kind = first switch { Sale s => s.Kind, null => Kind.None, _ => (Kind)Twice(1) };
        Sold?.Invoke(this, first);
        return f(first);
    }

    void IStore.Close() => Sold = null;

    public static Shop<T> operator +(Shop<T> a, Shop<T> b) => a.Join<T>(b);
    public static implicit operator int(Shop<T> shop) => shop.Size;

#if DEBUG
    internal extern static int @class(ref Item @event);
#endif

    protected enum Kind : byte { None, [Old] Sale = 2 }
}

public record Point(int X, [property: Key] int Y) : Shape(X), IPoint
{
    public double Length => Sqrt(X * X + Y * Y);
}

public readonly record struct Money(decimal Amount);

internal struct Pair { public int Left, Right; }

class Till(ILogger log) : Counter { void Ring() => log.Info("x"); }

interface INamed { string Name { get; } string Title() => Name; }

static class Extensions
{
    public static bool Fits(this Item item, (int Width, int Height) box) => item.Size < box.Width;
    extension(Item item) { public bool Cheap => item.Price < 1; }
}

static class Branches
{
#if NET
    static void Both(int a) => Old(a);
#elif MONO // both branches are whole
    static void Second(int b) => Older(b);
#else
    static int third = Oldest("#endif");
#endif
#if NET
    static void Head(Item a)
#else
    public static void OtherHead(Sale a) // no use
#endif
    {
        goto case Named;
    }
}
