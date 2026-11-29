use mem::raw_element;
use std::ptr::NonNull;

use crate::mem::{
    header::LinksHeader, traits::UnitList, unit::raw_link::LinkPart, LinksList, UnitUpdateMem,
};
use data::LinkReference;
use trees::{AbsoluteCircularLinkedList, AbsoluteLinkedList, LinkedList};

pub struct UnusedLinks<T: LinkReference> {
    mem: NonNull<[LinkPart<T>]>,
}

impl<T: LinkReference> UnusedLinks<T> {
    #[must_use]
    pub fn new(mem: NonNull<[LinkPart<T>]>) -> Self {
        Self { mem }
    }

    fn get_header(&self) -> &LinksHeader<T> {
        unsafe {
            raw_element(self.mem, 0)
                .expect("Header should be in memory")
                .cast()
                .as_ref()
        }
    }

    fn get_mut_header(&mut self) -> &mut LinksHeader<T> {
        unsafe {
            raw_element(self.mem, 0)
                .expect("Header should be in memory")
                .cast()
                .as_mut()
        }
    }

    fn get_link(&self, link: T) -> &LinkPart<T> {
        unsafe {
            raw_element(self.mem, link.as_())
                .expect("Link part should be in memory")
                .as_ref()
        }
    }

    fn get_mut_link(&mut self, link: T) -> &mut LinkPart<T> {
        unsafe {
            raw_element(self.mem, link.as_())
                .expect("Link part should be in memory")
                .as_mut()
        }
    }
}

impl<T: LinkReference> AbsoluteLinkedList<T> for UnusedLinks<T> {
    fn get_first(&self) -> T {
        self.get_header().first_free
    }

    fn get_last(&self) -> T {
        self.get_header().last_free
    }

    fn get_size(&self) -> T {
        self.get_header().free
    }

    fn set_first(&mut self, element: T) {
        self.get_mut_header().first_free = element;
    }

    fn set_last(&mut self, element: T) {
        self.get_mut_header().last_free = element;
    }

    fn set_size(&mut self, size: T) {
        self.get_mut_header().free = size;
    }
}

impl<T: LinkReference> LinkedList<T> for UnusedLinks<T> {
    fn get_previous(&self, element: T) -> T {
        self.get_link(element).source
    }

    fn get_next(&self, element: T) -> T {
        self.get_link(element).target
    }

    fn set_previous(&mut self, element: T, previous: T) {
        self.get_mut_link(element).source = previous;
    }

    fn set_next(&mut self, element: T, next: T) {
        self.get_mut_link(element).target = next;
    }
}

impl<T: LinkReference> AbsoluteCircularLinkedList<T> for UnusedLinks<T> {}

impl<T: LinkReference> LinksList<T> for UnusedLinks<T> {
    fn detach(&mut self, link: T) {
        AbsoluteCircularLinkedList::detach(self, link);
    }

    fn attach_as_first(&mut self, link: T) {
        AbsoluteCircularLinkedList::attach_as_first(self, link);
    }
}

impl<T: LinkReference> UnitUpdateMem<T> for UnusedLinks<T> {
    fn update_mem(&mut self, mem: NonNull<[LinkPart<T>]>) {
        self.mem = mem;
    }
}

impl<T: LinkReference> UnitList<T> for UnusedLinks<T> {}
