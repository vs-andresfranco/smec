use smec::{
    define_entity,
    EntityList,
    EntityBase,
    EntityOwnedBase,
};

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct ComponentA {
    alpha: f32,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct ComponentB {
    beta: i32,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct ComponentC {
    ceta: u32,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct CommonProp;

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct AgeProp {
    age: u32,
}

define_entity! {
    #[derive(Debug)]
    pub struct Entity {
        props => {
            common: CommonProp,
            age: AgeProp,
        },
        components => {
            a => ComponentA,
            b => ComponentB,
            c => ComponentC,
        }
    }
}

#[test]
fn entity_ops() {
    let mut entity_list: EntityList<EntityRef> = EntityList::new();

    let id_1 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 })
    );
    let id_2 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 5 })
    );
    let e1 = entity_list.get(id_1).unwrap();
    let x = e1.get::<ComponentA>().unwrap();
    debug_assert_eq!(x.alpha, 5.0);
    debug_assert_eq!(e1.get::<ComponentB>(), None);

    let e2 = entity_list.get_mut(id_2).unwrap();
    let x = e2.get_mut::<ComponentB>().unwrap();
    x.beta += 1;

    debug_assert!(e2.has::<ComponentB>());
    debug_assert!(! e2.has::<ComponentA>());
    e2.mutate(|c: &mut ComponentB| { c.beta += 1 });

    let v = e2.peek(|c: &ComponentB| c.beta );
    debug_assert_eq!(v, Some(7));


    entity_list.remove_component_for_entity::<ComponentB>(id_2);
    entity_list.add_component_for_entity(id_2, ComponentC { ceta: 7 });

    let e2 = entity_list.get(id_2).unwrap();
    debug_assert_eq!(e2.get::<ComponentB>(), None);
    debug_assert!(e2.get::<ComponentC>().is_some());
}

#[test]
fn entity_with_ops() {
    let e = Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 });
    let e = e.with_removed::<ComponentA>();
    debug_assert_eq!(e.get::<ComponentA>(), None);

    let e = e.with(ComponentB { beta: 5 });
    debug_assert_eq!(e.get::<ComponentB>().clone(), Some(&ComponentB { beta: 5 }));

    let e = e.with_mutation(|c: &mut ComponentB| {
        c.beta += 1;
    });

    debug_assert_eq!(e.get::<ComponentB>().clone(), Some(&ComponentB { beta: 6 }));
}

#[test]
fn entity_with_component_change() {
    use smec::ChangeComponent;

    let e = Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 })
            .with(ComponentB { beta: 5 });
    let e = e.with_component_change(|e: &mut Entity| -> ChangeComponent<ComponentA> {
        if let Some(_) = e.get::<ComponentB>() {
            ChangeComponent::Remove
        } else {
            ChangeComponent::NoChange
        }
    });

    debug_assert_eq!(e.get::<ComponentA>(), None);

    let e = e.with_component_change(|e: &mut Entity| -> ChangeComponent<ComponentA> {
        if let Some(ComponentB { beta }) = e.get::<ComponentB>() {
            ChangeComponent::Replace(ComponentA { alpha: 5.0 + (*beta as f32) })
        } else {
            ChangeComponent::NoChange
        }
    });

    debug_assert_eq!(e.get::<ComponentA>(), Some(&ComponentA { alpha: 10.0 }));

    let e = e.with_component_change(|e: &mut Entity| -> ChangeComponent<ComponentA> {
        if let Some(ComponentB { beta }) = e.get::<ComponentB>() {
            let beta = *beta;
            ChangeComponent::Mutate(Box::new(move |a: &mut ComponentA| {
                a.alpha += beta as f32;
            }))
        } else {
            ChangeComponent::NoChange
        }
    });

    debug_assert_eq!(e.get::<ComponentA>(), Some(&ComponentA { alpha: 15.0 }));
    
    let e = e.with_component_change(|_: &mut Entity| -> ChangeComponent<ComponentA> {
        ChangeComponent::NoChange
    });

    debug_assert_eq!(e.get::<ComponentA>(), Some(&ComponentA { alpha: 15.0 }));
}

#[test]
/// Tests that properties are available
fn entity_prop_ops() {
    let e = Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 });
    debug_assert_eq!(e.common, CommonProp);
    debug_assert_eq!(e.age, AgeProp { age: 5 });
}

#[test]
/// Tests immutable iteration, and also that bitsets can be added after adding entities.
/// Also test that iteration works even with a partial coverage of entities.
fn iter() {
    let mut entity_list: EntityList<EntityRef> = EntityList::new();

    let id_1 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 })
    );
    let id_2 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 1 }))
            .with(ComponentB { beta: 5 })
    );
    let id_3 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 6 })
            .with(ComponentA { alpha: 6.0 })
    );
    let id_4 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentC { ceta: 6 })
    );
    let id_5 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentA { alpha: 6.0 })
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );
    let id_6 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );
    let id_7 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentA { alpha: 6.0 })
            .with(ComponentB { beta: 6 })
    );
    let id_8 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentA { alpha: 6.0 })
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );

    entity_list.remove(id_5);
    entity_list.remove(id_7);

    let all_entities: Vec<_> = entity_list.iter_all().map(|(i, _e)| i).collect();
    // iter_single goes in storage order, not entity order
    let sorted = |mut v: Vec<smec::EntityId>| { v.sort(); v };
    let only_comp_a: Vec<_> = sorted(entity_list.iter_single::<ComponentA>().map(|(i, _e, _)| i).collect());
    let only_comp_b: Vec<_> = sorted(entity_list.iter_single::<ComponentB>().map(|(i, _e, _)| i).collect());
    let only_comp_c: Vec<_> = sorted(entity_list.iter_single::<ComponentC>().map(|(i, _e, _)| i).collect());
    let comp_a_and_b: Vec<_> = entity_list.iter::<(ComponentA, ComponentB)>().map(|(i, _e)| i).collect();
    let comp_a_and_c: Vec<_> = entity_list.iter::<(ComponentA, ComponentC)>().map(|(i, _e)| i).collect();
    let comp_b_and_c: Vec<_> = entity_list.iter::<(ComponentB, ComponentC)>().map(|(i, _e)| i).collect();
    let comp_all: Vec<_> = entity_list.iter::<(ComponentB, ComponentC, ComponentA)>().map(|(i, _e)| i).collect();

    debug_assert_eq!(all_entities, &[id_1, id_2, id_3, id_4, id_6, id_8]);

    debug_assert_eq!(only_comp_a, &[id_1, id_3, id_8]);
    debug_assert_eq!(only_comp_b, &[id_2, id_3, id_6, id_8]);
    debug_assert_eq!(only_comp_c, &[id_4, id_6, id_8]);

    debug_assert_eq!(comp_a_and_b, &[id_3, id_8]);
    debug_assert_eq!(comp_a_and_c, &[id_8]);
    debug_assert_eq!(comp_b_and_c, &[id_6, id_8]);
    
    debug_assert_eq!(comp_all, &[id_8]);
}

#[test]
/// Tests mutable iteration, and also that bitsets can be added before adding entities.
fn iter_mut() {
    let mut entity_list: EntityList<EntityRef> = EntityList::new();

    let id_1 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 })
    );
    let id_2 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 1 }))
            .with(ComponentB { beta: 5 })
    );
    let id_3 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 6 })
            .with(ComponentA { alpha: 6.0 })
    );
    let id_4 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentC { ceta: 6 })
    );
    let id_5 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );
    let id_6 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentA { alpha: 6.0 })
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );

    let all_entities: Vec<_> = entity_list.iter_all_mut().map(|(i, _e)| i).collect();
    let only_comp_a: Vec<_> = entity_list.iter_mut::<(ComponentA,)>().map(|(i, _e)| i).collect();
    let only_comp_b: Vec<_> = entity_list.iter_mut::<(ComponentB,)>().map(|(i, _e)| i).collect();
    let only_comp_c: Vec<_> = entity_list.iter_mut::<(ComponentC,)>().map(|(i, _e)| i).collect();
    let comp_a_and_b: Vec<_> = entity_list.iter_mut::<(ComponentA, ComponentB)>().map(|(i, _e)| i).collect();
    let comp_a_and_c: Vec<_> = entity_list.iter_mut::<(ComponentA, ComponentC)>().map(|(i, _e)| i).collect();
    let comp_b_and_c: Vec<_> = entity_list.iter_mut::<(ComponentB, ComponentC)>().map(|(i, _e)| i).collect();
    let comp_all: Vec<_> = entity_list.iter_mut::<(ComponentB, ComponentC, ComponentA)>().map(|(i, _e)| i).collect();

    debug_assert_eq!(all_entities, &[id_1, id_2, id_3, id_4, id_5, id_6]);

    debug_assert_eq!(only_comp_a, &[id_1, id_3, id_6]);
    debug_assert_eq!(only_comp_b, &[id_2, id_3, id_5, id_6]);
    debug_assert_eq!(only_comp_c, &[id_4, id_5, id_6]);

    debug_assert_eq!(comp_a_and_b, &[id_3, id_6]);
    debug_assert_eq!(comp_a_and_c, &[id_6]);
    debug_assert_eq!(comp_b_and_c, &[id_5, id_6]);
    
    debug_assert_eq!(comp_all, &[id_6]);


    let mut v: Vec<_> = Vec::new();

    for el in entity_list.iter_mut::<(ComponentA,)>().map(|(_i, e)| e) {
        v.push(el);
    }

    // // this is commented, but it should NOT compile if you uncomment it. If there is one day a
    // // way to create #[compile_fail] tests, then we could put that here.
    // for el in entity_list.iter_mut::<(ComponentB,)>().map(|(_i, e)| e) {
    //     v.push(el);
    // }
}

#[test]
/// Tests mutable iteration, and also that bitsets can be added before adding entities.
fn iter_refresh() {
    let mut entity_list: EntityList<EntityRef> = EntityList::new();

    let id_1 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 5 }))
            .with(ComponentA { alpha: 5.0 })
    );
    let id_2 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 1 }))
            .with(ComponentB { beta: 5 })
    );
    let id_3 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 6 })
            .with(ComponentA { alpha: 6.0 })
    );
    let id_4 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentC { ceta: 6 })
    );
    let id_5 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );
    let id_6 = entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: 6 }))
            .with(ComponentA { alpha: 6.0 })
            .with(ComponentB { beta: 6 })
            .with(ComponentC { ceta: 6 })
    );

    // no refresh needed: the list keeps the bitsets in sync
    assert!(entity_list.remove_component_for_entity::<ComponentB>(id_6).is_some());
    assert!(entity_list.add_component_for_entity(id_2, ComponentA { alpha: 4.0 }).is_none());

    let all_entities: Vec<_> = entity_list.iter_all_mut().map(|(i, _e)| i).collect();
    let only_comp_a: Vec<_> = entity_list.iter_mut::<(ComponentA,)>().map(|(i, _e)| i).collect();
    let only_comp_b: Vec<_> = entity_list.iter_mut::<(ComponentB,)>().map(|(i, _e)| i).collect();
    let only_comp_c: Vec<_> = entity_list.iter_mut::<(ComponentC,)>().map(|(i, _e)| i).collect();

    debug_assert_eq!(all_entities, &[id_1, id_2, id_3, id_4, id_5, id_6]);

    debug_assert_eq!(only_comp_a, &[id_1, id_2, id_3, id_6]);
    debug_assert_eq!(only_comp_b, &[id_2, id_3, id_5]);
    debug_assert_eq!(only_comp_c, &[id_4, id_5, id_6]);
}
#[test]
fn entity_list_clone_is_independent() {
    let mut list: EntityList<EntityRef> = EntityList::new();
    let id_1 = list.insert(Entity::new((CommonProp, AgeProp { age: 1 })).with(ComponentA { alpha: 1.0 }));
    let id_2 = list.insert(Entity::new((CommonProp, AgeProp { age: 2 })).with(ComponentB { beta: 2 }));

    let snapshot = list.clone();

    // mutating the original must not leak into the clone, through props or component storage
    list.get_mut(id_1).unwrap().age.age = 10;
    list.get_mut(id_1).unwrap().get_mut::<ComponentA>().unwrap().alpha = 10.0;
    list.add_component_for_entity(id_2, ComponentC { ceta: 3 });
    list.remove(id_2);

    let e1 = snapshot.get(id_1).unwrap();
    assert_eq!(e1.age.age, 1);
    assert_eq!(e1.get::<ComponentA>(), Some(&ComponentA { alpha: 1.0 }));
    let e2 = snapshot.get(id_2).unwrap();
    assert_eq!(e2.get::<ComponentB>(), Some(&ComponentB { beta: 2 }));
    assert_eq!(e2.get::<ComponentC>(), None);
    assert_eq!(snapshot.iter::<(ComponentB,)>().count(), 1);
    assert_eq!(list.iter::<(ComponentB,)>().count(), 0);
}

#[test]
fn entity_list_clone_from_roundtrip() {
    let mut big: EntityList<EntityRef> = EntityList::new();
    let ids: Vec<_> = (0..5).map(|i| big.insert(
        Entity::new((CommonProp, AgeProp { age: i })).with(ComponentA { alpha: i as f32 })
    )).collect();
    big.remove(ids[1]); // leave a free slot in the middle

    let mut small: EntityList<EntityRef> = EntityList::new();
    let small_id = small.insert(Entity::new((CommonProp, AgeProp { age: 99 })).with(ComponentB { beta: 99 }));

    // grow: small -> big layout
    let mut target = small.clone();
    target.clone_from(&big);
    assert_eq!(target.len(), 4);
    assert!(target.get(ids[1]).is_none());
    for &i in &[0usize, 2, 3, 4] {
        let e = target.get(ids[i]).unwrap();
        assert_eq!(e.age.age, i as u32);
        assert_eq!(e.get::<ComponentA>(), Some(&ComponentA { alpha: i as f32 }));
    }
    // the clone owns its storage: editing it leaves `big` alone
    target.get_mut(ids[0]).unwrap().get_mut::<ComponentA>().unwrap().alpha = -1.0;
    assert_eq!(big.get(ids[0]).unwrap().get::<ComponentA>(), Some(&ComponentA { alpha: 0.0 }));

    // shrink: big layout -> small
    target.clone_from(&small);
    assert_eq!(target.len(), 1);
    assert_eq!(target.get(small_id).unwrap().get::<ComponentB>(), Some(&ComponentB { beta: 99 }));
    assert_eq!(target.iter::<(ComponentA,)>().count(), 0);
}


/// Removing swaps the last component into the hole: the moved entity must still find its component,
/// and a clone must keep the same storage order.
#[test]
fn dense_swap_remove() {
    let mut entity_list: EntityList<EntityRef> = EntityList::new();
    let ids: Vec<_> = (0..10).map(|i| entity_list.insert(
        Entity::new((CommonProp, AgeProp { age: i })).with(ComponentB { beta: i as i32 })
    )).collect();
    entity_list.remove(ids[2]);
    entity_list.remove_component_for_entity::<ComponentB>(ids[4]);
    entity_list.add_component_for_entity(ids[4], ComponentB { beta: 40 });
    entity_list.remove(ids[0]);
    let new_id = entity_list.insert(Entity::new((CommonProp, AgeProp { age: 99 })).with(ComponentB { beta: 99 }));
    for (id, age) in ids.iter().zip(0..).filter(|(_, a)| *a != 2 && *a != 0) {
        let expected = if age == 4 { 40 } else { age as i32 };
        assert_eq!(entity_list.get(*id).unwrap().get::<ComponentB>().unwrap().beta, expected);
    }
    assert_eq!(entity_list.get(new_id).unwrap().get::<ComponentB>().unwrap().beta, 99);
    let order: Vec<_> = entity_list.iter_single::<ComponentB>().map(|(i, _, c)| (i, c.beta)).collect();
    assert_eq!(order.len(), 9);
    for (i, _, c) in entity_list.iter_single::<ComponentB>() {
        assert_eq!(entity_list.get(i).unwrap().get::<ComponentB>().unwrap().beta, c.beta);
    }
    let cloned = entity_list.clone();
    let cloned_order: Vec<_> = cloned.iter_single::<ComponentB>().map(|(i, _, c)| (i, c.beta)).collect();
    assert_eq!(order, cloned_order);
    let mut target: EntityList<EntityRef> = EntityList::new();
    target.insert(Entity::new((CommonProp, AgeProp { age: 1 })).with(ComponentB { beta: 1 }));
    target.clone_from(&entity_list);
    let target_order: Vec<_> = target.iter_single::<ComponentB>().map(|(i, _, c)| (i, c.beta)).collect();
    assert_eq!(order, target_order);
}
