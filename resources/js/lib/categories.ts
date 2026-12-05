import {
    BedDouble,
    Car,
    Droplet,
    Dumbbell,
    Ellipsis,
    Flame,
    Fuel,
    Gift,
    House,
    Landmark,
    Package,
    Palette,
    ParkingMeter,
    PartyPopper,
    Pill,
    Plane,
    Receipt,
    Repeat,
    Shield,
    ShieldCheck,
    ShoppingBasket,
    Sofa,
    SprayCan,
    Stethoscope,
    Ticket,
    TrainFront,
    Trash,
    Tv,
    UtensilsCrossed,
    Wifi,
    Wine,
    Wrench,
    Zap,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

/**
 * Icons per category key (`group.category`). The keys come from the server
 * (`Category` in src/models/expense.rs); a key without an icon gets the "other" icon.
 */
const icons: Record<string, LucideIcon> = {
    'utilities.water': Droplet,
    'utilities.electricity': Zap,
    'utilities.heating': Flame,
    'utilities.internet': Wifi,
    'utilities.cleaning': SprayCan,
    'utilities.serafe': Tv,
    'utilities.waste': Trash,
    'utilities.subscriptions': Repeat,
    'home.rent': House,
    'home.mortgage_interest': Landmark,
    'home.maintenance': Wrench,
    'home.supplies': Package,
    'home.furniture': Sofa,
    'home.contents_insurance': ShieldCheck,
    'transport.car': Car,
    'transport.fuel': Fuel,
    'transport.parking': ParkingMeter,
    'transport.public': TrainFront,
    'holidays.hotel': BedDouble,
    'holidays.flights': Plane,
    'holidays.activities': Ticket,
    'food.groceries': ShoppingBasket,
    'food.restaurants': UtensilsCrossed,
    'food.drinks': Wine,
    'leisure.going_out': PartyPopper,
    'leisure.sport': Dumbbell,
    'leisure.hobbies': Palette,
    'health.pharmacy': Pill,
    'health.doctor': Stethoscope,
    'finance.taxes': Receipt,
    'finance.insurance': Shield,
    'general.gifts': Gift,
};

export function categoryIcon(key: string | null): LucideIcon {
    return (key && icons[key]) || Ellipsis;
}

export function categoryGroup(key: string): string {
    return key.split('.')[0];
}

/** The keys grouped for a `<select>` with `<optgroup>`s, in the server's order. */
export function groupCategories(keys: string[]): [string, string[]][] {
    const groups = new Map<string, string[]>();
    for (const key of keys) {
        const group = categoryGroup(key);
        groups.set(group, [...(groups.get(group) ?? []), key]);
    }
    return [...groups];
}
